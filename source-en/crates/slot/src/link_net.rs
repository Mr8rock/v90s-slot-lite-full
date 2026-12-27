use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use slot_retro::LinkChannel;

#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Cancel {
        Cancel::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

const POLL_MS: u64 = 50;

pub const HOST_BOUND: Duration = Duration::from_secs(30);

const CONTROL_ENDED: u8 = 0x00;

const BYE_MS: u64 = 100;

enum Out {
    Packet(Vec<u8>),
    Control(u8, Sender<()>),
    Announce(Vec<u8>, Sender<()>),
}

#[derive(Clone)]
pub(crate) struct Room {
    live: Arc<AtomicBool>,
    resync: Arc<AtomicBool>,
    next_game: Arc<std::sync::Mutex<Option<crate::link_room::GameStart>>>,
    writer: Sender<Out>,
}

impl Room {
    // The handshake and the first core packet can reach the same reader
    // iteration. Apply this both on the socket and on the inbox boundary.
    fn handle(&self, packet: &[u8]) -> bool {
        if !self.live.load(Ordering::Acquire) {
            return false;
        }
        if let Some(game) = crate::link_room::decode_game_start(packet) {
            *self.next_game.lock().unwrap_or_else(|e| e.into_inner()) = Some(game);
            return true;
        }
        match packet {
            [0x13] => {
                let _ = self.writer.send(Out::Packet(vec![0x14]));
                true
            }
            [0x11] | [0x1c] => {
                self.resync.store(true, Ordering::Release);
                true
            }
            [0x14] | [0x12, 0..=2] => true,
            [0x1b, ..] if packet.len() == 11 => {
                let offset = i16::from_le_bytes([packet[9], packet[10]]);
                (-720..=840).contains(&offset)
            }
            _ => false,
        }
    }

    pub(crate) fn take_resync(&self) -> bool {
        self.resync.swap(false, Ordering::AcqRel)
    }

    pub(crate) fn invite(&self, game: &crate::link_room::GameStart) -> bool {
        let (ack, done) = channel();
        self.writer
            .send(Out::Announce(
                crate::link_room::game_start_packet(game),
                ack,
            ))
            .is_ok()
            && done.recv_timeout(Duration::from_millis(250)).is_ok()
    }

    pub(crate) fn take_game(&self) -> Option<crate::link_room::GameStart> {
        self.next_game
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
    }
}

pub struct TcpLink {
    room: Room,
    outbox: Sender<Out>,
    inbox: Receiver<Vec<u8>>,
    stream: TcpStream,
    closed: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
    pub(crate) peer_game: Option<String>,
    pub(crate) follow: Option<crate::link_room::Follow>,
}

impl TcpLink {
    pub(crate) fn activate_room(&self) -> Room {
        self.room.live.store(true, Ordering::Release);
        self.room.clone()
    }

    pub fn host_until(
        addr: &str,
        port: u16,
        bound: Duration,
        cancel: &Cancel,
    ) -> std::io::Result<TcpLink> {
        let listener = TcpListener::bind((addr, port))?;
        listener.set_nonblocking(true)?;
        let deadline = Instant::now() + bound;
        loop {
            if cancel.is_cancelled() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "cancelled while waiting for a peer",
                ));
            }
            match listener.accept() {
                Ok((stream, _peer)) => {
                    stream.set_nonblocking(false)?;
                    return TcpLink::wrap(stream);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
            if Instant::now() >= deadline {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "no peer arrived",
                ));
            }
            std::thread::sleep(Duration::from_millis(POLL_MS));
        }
    }

    pub fn host(addr: &str, port: u16) -> std::io::Result<TcpLink> {
        TcpLink::host_until(addr, port, HOST_BOUND, &Cancel::new())
    }

    pub fn join_until(
        addr: &str,
        port: u16,
        bound: Duration,
        cancel: &Cancel,
    ) -> std::io::Result<TcpLink> {
        let socket = (addr, port).to_socket_addrs()?.next().ok_or_else(||
            std::io::Error::new(std::io::ErrorKind::AddrNotAvailable, "no host address"))?;
        let deadline = Instant::now() + bound;
        loop {
            if cancel.is_cancelled() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "cancelled while reaching for the host",
                ));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "never reached the host"));
            }
            if let Ok(stream) = TcpStream::connect_timeout(&socket, remaining.min(Duration::from_millis(500))) {
                return TcpLink::wrap(stream);
            }
            if Instant::now() >= deadline {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "never reached the host",
                ));
            }
            std::thread::sleep(Duration::from_millis(POLL_MS));
        }
    }

    pub fn join(addr: &str, port: u16) -> std::io::Result<TcpLink> {
        TcpLink::wrap(TcpStream::connect((addr, port))?)
    }

    fn wrap(stream: TcpStream) -> std::io::Result<TcpLink> {
        stream.set_nodelay(true)?;
        let mut reader = stream.try_clone()?;
        let mut writer = stream.try_clone()?;
        let (rtx, inbox) = channel();
        let (wtx, wrx) = channel::<Out>();
        let closed = Arc::new(AtomicBool::new(false));
        let reader_closed = closed.clone();
        let ended = Arc::new(AtomicBool::new(false));
        let reader_ended = ended.clone();
        let room = Room {
            resync: Default::default(),
            live: Arc::new(AtomicBool::new(false)),
            next_game: Default::default(),
            writer: wtx.clone(),
        };
        let reader_room = room.clone();

        std::thread::spawn(move || {
            let mut header = [0u8; 2];
            let mut control = false;
            loop {
                if reader.read_exact(&mut header).is_err() {
                    reader_closed.store(true, Ordering::Release);
                    return;
                }
                let len = u16::from_be_bytes(header) as usize;
                if len == 0 && !control {
                    control = true;
                    continue;
                }
                let mut buf = vec![0u8; len];
                if len > 0 && reader.read_exact(&mut buf).is_err() {
                    reader_closed.store(true, Ordering::Release);
                    return;
                }
                if std::mem::take(&mut control) {
                    if buf.first() == Some(&CONTROL_ENDED) {
                        reader_ended.store(true, Ordering::Release);
                    }
                    continue;
                }
                if reader_room.handle(&buf) {
                    continue;
                }
                if rtx.send(buf).is_err() {
                    return;
                }
            }
        });

        std::thread::spawn(move || {
            for out in wrx.iter() {
                match out {
                    Out::Packet(buf) => {
                        let Ok(len) = u16::try_from(buf.len()) else {
                            continue;
                        };
                        if writer.write_all(&len.to_be_bytes()).is_err() {
                            return;
                        }
                        if writer.write_all(&buf).is_err() {
                            return;
                        }
                    }
                    Out::Announce(buf, ack) => {
                        let len = buf.len() as u16;
                        if writer
                            .write_all(&len.to_be_bytes())
                            .and_then(|()| writer.write_all(&buf))
                            .is_err()
                        {
                            return;
                        }
                        let _ = ack.send(());
                    }
                    Out::Control(op, ack) => {
                        if writer.write_all(&[0, 0, 0, 1, op]).is_err() {
                            return;
                        }
                        let _ = ack.send(());
                    }
                }
            }
        });

        Ok(TcpLink {
            outbox: wtx,
            inbox,
            stream,
            closed,
            ended,
            room,
            peer_game: None,
            follow: None,
        })
    }

    pub(crate) fn send_before_close(&self, packet: Vec<u8>) {
        let (ack, wrote) = channel();
        if self.outbox.send(Out::Announce(packet, ack)).is_ok() {
            let _ = wrote.recv_timeout(Duration::from_millis(250));
        }
    }

    pub fn send_end(&mut self) {
        let (ack, wrote) = channel();
        if self.outbox.send(Out::Control(CONTROL_ENDED, ack)).is_err() {
            return;
        }
        let _ = wrote.recv_timeout(Duration::from_millis(BYE_MS));
    }

    pub fn nodelay(&self) -> std::io::Result<bool> {
        self.stream.nodelay()
    }
}

impl Drop for TcpLink {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

impl LinkChannel for TcpLink {
    fn send(&mut self, _flags: i32, buf: &[u8]) {
        if buf.is_empty() {
            return;
        }
        let _ = self.outbox.send(Out::Packet(buf.to_vec()));
    }

    fn try_recv(&mut self) -> Option<Vec<u8>> {
        loop {
            match self.inbox.try_recv() {
                Ok(p) if self.room.handle(&p) => continue,
                Ok(p) => return Some(p),
                Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => return None,
            }
        }
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    fn send_end(&mut self) {
        TcpLink::send_end(self);
    }

    fn peer_ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }
}
