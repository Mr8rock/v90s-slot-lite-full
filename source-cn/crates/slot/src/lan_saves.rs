#[path = "lan_linkslot.rs"]
mod linkslot;

use crate::link_net::Cancel;
use crate::pegasus::{read, send, text};
use sha2::{Digest, Sha256};
use slot_store::{atomic_write, Cart};
use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const PORT: u16 = 45180;
const LIMIT: usize = 1024 * 1024;
const MAGIC: &[u8] = b"SLOT-SAVE-LAN-1";
const WAIT: Duration = Duration::from_secs(90);

pub(crate) enum Input {
    Direction(bool),
    Game(usize),
    Confirm(bool),
}

pub(crate) enum Event {
    Connected(IpAddr),
    Pick,
    Receive,
    Confirm(String),
    Done(io::Result<&'static str>),
}

pub(crate) struct Job {
    cancel: Cancel,
    socket: Arc<Mutex<Option<TcpStream>>>,
    input: mpsc::Sender<Input>,
    pub events: mpsc::Receiver<Event>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Ok(socket) = self.socket.lock() {
            if let Some(socket) = &*socket {
                let _ = socket.shutdown(Shutdown::Both);
            }
        }
    }
}

impl Job {
    pub fn start(
        root: PathBuf,
        carts: Vec<Cart>,
        host: bool,
        linkslot_peer: bool,
    ) -> io::Result<Self> {
        let (input, actions) = mpsc::channel();
        let (events, output) = mpsc::channel();
        let socket = Arc::new(Mutex::new(None));
        let shared = Arc::clone(&socket);
        let cancel = Cancel::new();
        let stop = cancel.clone();
        std::thread::Builder::new()
            .name("slot-lan-save".into())
            .spawn(move || {
                let result = (|| {
                    let port = if linkslot_peer {
                        crate::link_start::link_port()
                    } else {
                        PORT
                    };
                    let mut stream = connect(host, port, &stop)?;
                    {
                        let mut live = shared.lock().map_err(|_| fail("连接状态已中断"))?;
                        if stop.is_cancelled() {
                            return Err(fail("连接已取消"));
                        }
                        *live = Some(stream.try_clone()?);
                    }
                    stream.set_read_timeout(Some(Duration::from_secs(6)))?;
                    stream.set_write_timeout(Some(Duration::from_secs(6)))?;
                    if !linkslot_peer {
                        send(&mut stream, MAGIC)?;
                        if read(&mut stream, 64)? != MAGIC {
                            return Err(fail("对方的局域网同步协议不同"));
                        }
                    }
                    events
                        .send(Event::Connected(stream.peer_addr()?.ip()))
                        .map_err(|_| fail("连接已取消"))?;
                    stream.set_read_timeout(Some(WAIT))?;
                    let result = if linkslot_peer {
                        linkslot::run(&mut stream, &root, &carts, &actions, &events, &stop)
                    } else {
                        exchange(&mut stream, &root, &carts, &actions, &events, &stop)
                    };
                    if let Err(error) = &result {
                        if !linkslot_peer {
                            let _ = send(&mut stream, format!("ERROR {error}").as_bytes());
                        }
                    }
                    let _ = stream.shutdown(Shutdown::Both);
                    result
                })();
                let _ = events.send(Event::Done(result));
            })?;
        Ok(Self {
            cancel,
            socket,
            input,
            events: output,
        })
    }

    pub fn send(&self, input: Input) {
        let _ = self.input.send(input);
    }
}

fn fail(message: &str) -> io::Error {
    io::Error::other(message)
}

fn connect(host: bool, port: u16, cancel: &Cancel) -> io::Result<TcpStream> {
    if host {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        listener.set_nonblocking(true)?;
        // The responder uses a dedicated port, independent of game multiplayer.
        let discovery = Cancel::new();
        crate::link_wifi::advertise(port.saturating_add(1), discovery.clone());
        let result = (|| {
            let deadline = Instant::now() + Duration::from_secs(60);
            while !cancel.is_cancelled() && Instant::now() < deadline {
                match listener.accept() {
                    Ok((stream, _)) => {
                        // Winsock accepts with the listener's nonblocking mode.
                        stream.set_nonblocking(false)?;
                        return Ok(stream);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                    Err(error) => return Err(error),
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(fail("未找到另一台掌机"))
        })();
        discovery.cancel();
        result
    } else {
        let ip = crate::link_wifi::discover(port.saturating_add(1), cancel)
            .ok_or_else(|| fail("未找到主机，请确认在同一网络"))?;
        TcpStream::connect_timeout(&SocketAddr::from((ip, port)), Duration::from_secs(3))
    }
}

fn next(actions: &mpsc::Receiver<Input>) -> io::Result<Input> {
    actions
        .recv_timeout(WAIT)
        .map_err(|_| fail("操作已取消或超时"))
}

fn peer_text(stream: &mut TcpStream) -> io::Result<String> {
    let message = text(stream)?;
    match message.strip_prefix("ERROR ") {
        Some(message) => Err(fail(message)),
        None => Ok(message),
    }
}

fn exchange(
    stream: &mut TcpStream,
    root: &Path,
    carts: &[Cart],
    actions: &mpsc::Receiver<Input>,
    events: &mpsc::Sender<Event>,
    cancel: &Cancel,
) -> io::Result<&'static str> {
    let Input::Direction(outgoing) = next(actions)? else {
        return Err(fail("请先选择方向"));
    };
    send(stream, if outgoing { b"SEND" } else { b"RECV" })?;
    let peer = peer_text(stream)?;
    if peer != if outgoing { "RECV" } else { "SEND" } {
        return Err(fail("两台掌机需要选择相反的传输方向"));
    }
    if outgoing {
        let _ = events.send(Event::Pick);
        let Input::Game(index) = next(actions)? else {
            return Err(fail("请先选择游戏"));
        };
        let cart = carts.get(index).ok_or_else(|| fail("未找到所选游戏"))?;
        let data = read_outgoing(root, cart)?;
        let digest = crate::rom_id::digest_file(&cart.rom)?;
        send(stream, cart.platform.dir_name().as_bytes())?;
        send(stream, cart.stem.as_bytes())?;
        send(stream, &digest)?;
        if peer_text(stream)? != "ACCEPT" {
            return Err(fail("对方取消了传输"));
        }
        send(stream, &Sha256::digest(&data))?;
        send(stream, &data)?;
        if peer_text(stream)? != "OK" {
            return Err(fail("对方未确认写入"));
        }
        Ok("存档已转出")
    } else {
        let _ = events.send(Event::Receive);
        let platform = peer_text(stream)?;
        let name = peer_text(stream)?;
        let digest = read(stream, 32)?;
        if digest.len() != 32 {
            return Err(fail("游戏校验信息无效"));
        }
        let cart = match_cart(carts, &platform, &name, &digest, cancel)?;
        let _ = events.send(Event::Confirm(cart.stem.clone()));
        if !matches!(next(actions)?, Input::Confirm(true)) {
            return Err(fail("接收已取消"));
        }
        send(stream, b"ACCEPT")?;
        let hash = read(stream, 32)?;
        let data = read(stream, LIMIT)?;
        if data.is_empty() || hash.as_slice() != &Sha256::digest(&data)[..] {
            return Err(fail("存档校验失败"));
        }
        if cancel.is_cancelled() {
            return Err(fail("接收已取消"));
        }
        install(root, cart, &data)?;
        send(stream, b"OK")?;
        Ok("存档已转入，请在游戏内读档")
    }
}

fn read_outgoing(root: &Path, cart: &Cart) -> io::Result<Vec<u8>> {
    crate::persist::read_sav(root, cart.platform, &cart.stem)?
        .filter(|bytes| !bytes.is_empty() && bytes.len() <= LIMIT)
        .ok_or_else(|| fail("此游戏没有可传输的游戏内存档"))
}

fn match_cart<'a>(
    carts: &'a [Cart],
    platform: &str,
    name: &str,
    digest: &[u8],
    cancel: &Cancel,
) -> io::Result<&'a Cart> {
    let mut candidates: Vec<_> = carts
        .iter()
        .filter(|cart| cart.platform.dir_name() == platform)
        .collect();
    candidates.sort_by_key(|cart| cart.stem != name);
    for cart in candidates {
        if cancel.is_cancelled() {
            return Err(fail("接收已取消"));
        }
        if crate::rom_id::digest_file(&cart.rom)
            .ok()
            .as_ref()
            .is_some_and(|found| found.as_slice() == digest)
        {
            if duplicate(carts, cart) {
                return Err(fail("本机有同名游戏，请先区分名称"));
            }
            return Ok(cart);
        }
    }
    Err(fail("本机没有内容相同的 ROM"))
}

pub(crate) fn duplicate(carts: &[Cart], cart: &Cart) -> bool {
    carts
        .iter()
        .filter(|other| {
            other.platform == cart.platform && other.stem.eq_ignore_ascii_case(&cart.stem)
        })
        .take(2)
        .count()
        > 1
}

fn install(root: &Path, cart: &Cart, data: &[u8]) -> io::Result<()> {
    crate::save_backup::probe(root)?;
    let old = crate::persist::read_sav(root, cart.platform, &cart.stem)?;
    if old.as_deref() == Some(data) {
        return Ok(());
    }
    if let Some(old) = old.as_ref() {
        let folder = slot_store::progress_dir(
            root.join("Backups/LanSync").join(cart.platform.dir_name()),
            &cart.stem,
        );
        fs::create_dir_all(&folder)?;
        atomic_write(&folder.join(format!("{:x}.sav", Sha256::digest(old))), old)?;
    }
    use crate::app::linksave_menu::{record_import, repair_import};
    repair_import(root, cart.platform, &cart.stem)?;
    record_import(root, cart.platform, &cart.stem, old.as_deref())?;
    crate::persist::write_sav(root, cart.platform, &cart.stem, data)?;
    repair_import(root, cart.platform, &cart.stem)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(root: &Path, name: &str) -> Cart {
        for dir in ["System", "Games/GBA", "Config", "Saves/GBA"] { fs::create_dir_all(root.join(dir)).unwrap(); }
        fs::write(root.join("Games/GBA").join(format!("{name}.gba")), b"sample ROM").unwrap();
        slot_store::scan(root).unwrap().remove(0)
    }

    #[test]
    fn accepted_stream_waits_for_delayed_peer() {
        let reserve = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = reserve.local_addr().unwrap().port();
        drop(reserve);
        let cancel = Cancel::new();
        std::thread::scope(|scope| {
            let host = scope.spawn(|| {
                let mut stream = connect(true, port, &cancel)?;
                stream.set_read_timeout(Some(Duration::from_secs(3)))?;
                send(&mut stream, MAGIC)?;
                read(&mut stream, 64)
            });
            let addr = (Ipv4Addr::LOCALHOST, port);
            let deadline = Instant::now() + Duration::from_secs(3);
            let peer = loop {
                match TcpStream::connect(addr) {
                    Ok(stream) => break Ok(stream),
                    Err(error) if Instant::now() >= deadline => break Err(error),
                    Err(_) => std::thread::sleep(Duration::from_millis(10)),
                }
            };
            if peer.is_err() {
                cancel.cancel();
            }
            let mut peer = peer.unwrap();
            peer.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            assert_eq!(read(&mut peer, 64).unwrap(), MAGIC);
            std::thread::sleep(Duration::from_millis(100));
            let sent = send(&mut peer, MAGIC);
            assert_eq!(host.join().unwrap().unwrap(), MAGIC);
            sent.unwrap();
        });
    }

    #[test]
    fn both_transports_confirm_backup_and_install_battery_save() {
        for standard in [false, true] {
            let send_root = tempfile::tempdir().unwrap();
            let recv_root = tempfile::tempdir().unwrap();
            let sender = fixture(send_root.path(), "Sender");
            let receiver = fixture(recv_root.path(), "接收端改名");
            let previous = vec![2; 8192];
            let current = vec![7; 32769];
            crate::persist::write_sav(send_root.path(), sender.platform, &sender.stem, &current).unwrap();
            crate::persist::write_sav(recv_root.path(), receiver.platform, &receiver.stem, &previous).unwrap();
            let ring = slot_store::StateRing::new(recv_root.path(), receiver.platform, slot_store::Core::Mgba, &receiver.stem);
            ring.write_resume(b"previous session").unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut a = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            let mut b = listener.accept().unwrap().0;
            for stream in [&a,&b] { stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap(); }
            let (txa, rxa) = mpsc::channel();
            let (txb, rxb) = mpsc::channel();
            let (ev_a, ev_ra) = mpsc::channel();
            let (ev_b, ev_rb) = mpsc::channel();
            txa.send(Input::Direction(true)).unwrap();
            txa.send(Input::Game(0)).unwrap();
            txb.send(Input::Direction(false)).unwrap();
            let event = Duration::from_secs(5);
            let run = if standard { linkslot::run } else { exchange };
            std::thread::scope(|scope| {
                let from = send_root.path();
                let to = recv_root.path();
                let sender = &sender;
                let receiver = &receiver;
                let out = scope.spawn(move || run(&mut a, from, std::slice::from_ref(sender), &rxa, &ev_a, &Cancel::new()));
                let incoming = scope.spawn(move || run(&mut b, to, std::slice::from_ref(receiver), &rxb, &ev_b, &Cancel::new()));
                assert!(matches!(ev_ra.recv_timeout(event).unwrap(), Event::Pick));
                assert!(matches!(ev_rb.recv_timeout(event).unwrap(), Event::Receive));
                assert!(matches!(ev_rb.recv_timeout(event).unwrap(), Event::Confirm(name) if name == receiver.stem));
                assert_eq!(crate::persist::read_sav(recv_root.path(), receiver.platform, &receiver.stem).unwrap(), Some(previous.clone()));
                txb.send(Input::Confirm(true)).unwrap();
                out.join().unwrap().unwrap();
                incoming.join().unwrap().unwrap();
            });
            assert_eq!(crate::persist::read_sav(recv_root.path(), receiver.platform, &receiver.stem).unwrap(), Some(current));
            assert!(ring.read_resume().unwrap().is_none());
            let backup = slot_store::progress_dir(recv_root.path().join("Backups/LanSync/GBA"), &receiver.stem)
                .join(format!("{:x}.sav", Sha256::digest(&previous)));
            assert_eq!(fs::read(backup).unwrap(), previous);
        }
    }
}
