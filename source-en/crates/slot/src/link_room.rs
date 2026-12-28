// linkSlot room negotiation for the handheld platforms.
use crate::link_net::{Cancel, TcpLink};
use crate::rom_id::{digest_file, Digest};
use slot_retro::{LinkChannel, NETPACKET_RELIABLE};
use slot_store::{Core, Platform};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};
const KIND_GAME_START: u8 = 0x10;
const KIND_GAME_REFUSE: u8 = 0x12;
const KIND_PING: u8 = 0x13;
const KIND_PONG: u8 = 0x14;

/// Why one end will not follow the other into a game.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum FollowRefusal {
    /// The player said no.
    Declined,
    /// The cart is not on this card.
    MissingRom,
    /// Something local says "not now": a one-cart card, a read-only card, a
    /// write in flight.
    Busy,
}

impl FollowRefusal {
    pub fn code(self) -> u8 {
        match self {
            FollowRefusal::Declined => 0,
            FollowRefusal::MissingRom => 1,
            FollowRefusal::Busy => 2,
        }
    }

    pub fn from_code(code: u8) -> Option<FollowRefusal> {
        Some(match code {
            0 => FollowRefusal::Declined,
            1 => FollowRefusal::MissingRom,
            2 => FollowRefusal::Busy,
            _ => return None,
        })
    }

    pub fn text(self) -> &'static str {
        match self {
            FollowRefusal::Declined => "Peer rejected the swap",
            FollowRefusal::MissingRom => "Peer does not have this cart",
            FollowRefusal::Busy => "Peer cannot swap right now",
        }
    }
}

/// Longest game name carried by [`GameStart`], in bytes.
pub const GAME_NAME_MAX: usize = 32;

/// What a game says when it starts, so the other end can compare without a
/// cable: same machine, same cart.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameStart {
    pub platform: u8,
    pub core: u8,
    pub rom: Digest,
    pub name: String,
}

impl GameStart {
    /// Whether both ends are running the same cart on the same machine.
    pub fn agrees(&self, peer: &GameStart) -> bool {
        self.platform == peer.platform && self.core == peer.core && self.rom == peer.rom
    }
}

pub fn game_start_packet(start: &GameStart) -> Vec<u8> {
    let mut end = 0;
    for (at, ch) in start.name.trim().char_indices() {
        let next = at + ch.len_utf8();
        if next > GAME_NAME_MAX {
            break;
        }
        end = next;
    }
    let mut out = Vec::with_capacity(36 + end);
    out.push(KIND_GAME_START);
    out.push(start.platform);
    out.push(start.core);
    out.extend_from_slice(&start.rom);
    out.push(end as u8);
    out.extend_from_slice(&start.name.trim().as_bytes()[..end]);
    out
}

pub fn decode_game_start(buf: &[u8]) -> Option<GameStart> {
    // kind, platform, core, rom (32), name length, name: the length sits at
    // 35 and the name starts at 36.
    if buf.len() < 36 || buf[0] != KIND_GAME_START {
        return None;
    }
    let name_len = *buf.get(35)? as usize;
    let name = buf.get(36..36 + name_len)?;
    if name_len > GAME_NAME_MAX || buf.len() != 36 + name_len {
        return None;
    }
    Some(GameStart {
        platform: buf[1],
        core: buf[2],
        rom: buf[3..35].try_into().ok()?,
        name: String::from_utf8_lossy(name).trim().to_string(),
    })
}

pub fn refuse_packet(reason: FollowRefusal) -> [u8; 2] {
    [KIND_GAME_REFUSE, reason.code()]
}

pub fn decode_refuse(buf: &[u8]) -> Option<FollowRefusal> {
    if buf.len() != 2 || buf[0] != KIND_GAME_REFUSE {
        return None;
    }
    FollowRefusal::from_code(buf[1])
}

pub fn pong_packet() -> [u8; 1] {
    [KIND_PONG]
}

pub fn is_ping(buf: &[u8]) -> bool {
    buf.first() == Some(&KIND_PING)
}

pub(crate) fn identify(
    path: &Path,
    platform: Platform,
    core: Core,
    name: &str,
) -> io::Result<GameStart> {
    // linkSlot's fixed wire order is independent of the user's shelf order.
    let platform = match platform {
        Platform::Fc | Platform::Sfc => return Err(io::Error::other("Link Play unsupported on this platform")),
        Platform::Gba => 0,
        Platform::Gb => 1,
        Platform::Gbc => 2,
    };
    Ok(GameStart {
        platform,
        core: core.index() as u8,
        rom: digest_file(path)?,
        name: name.to_owned(),
    })
}

#[derive(Clone)]
pub(crate) struct Follow {
    pub path: std::path::PathBuf,
    pub core: Core,
    pub name: String,
}

pub(crate) type Library = Vec<(Platform, std::path::PathBuf, String)>;

pub(crate) fn find_game(peer: &GameStart, library: &Library, cancel: &Cancel) -> Option<Follow> {
    let platform = match peer.platform {
        0 => Platform::Gba,
        1 => Platform::Gb,
        2 => Platform::Gbc,
        _ => return None,
    };
    let core = match peer.core {
        0 => Core::Mgba,
        1 => Core::Gpsp,
        _ => return None,
    };
    if !core.runs(platform) {
        return None;
    }
    let mut choices: Vec<_> = library.iter().filter(|(p, _, _)| *p == platform).collect();
    choices.sort_by_key(|(_, _, stem)| !stem.starts_with(&peer.name));
    for (_, path, name) in choices {
        if cancel.is_cancelled() {
            break;
        }
        if digest_file(path).ok().as_ref() == Some(&peer.rom) {
            return Some(Follow {
                path: path.clone(),
                core,
                name: name.clone(),
            });
        }
    }
    None
}

pub(crate) fn agree(
    link: &mut TcpLink,
    game: &GameStart,
    cancel: &Cancel,
    role: crate::link_radio::LinkRole,
    library: Option<&Library>,
) -> io::Result<()> {
    link.send(NETPACKET_RELIABLE, &game_start_packet(game));
    let began = Instant::now();
    let mut invited = None;
    loop {
        if cancel.is_cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        if let Some(packet) = link.try_recv() {
            if let Some(peer) = decode_game_start(&packet) {
                if game.agrees(&peer) {
                    link.activate_room();
                    link.peer_game = Some(peer.name);
                    return Ok(());
                }
                let mismatch = if game.platform != peer.platform || game.rom != peer.rom { "game" } else { "core" };
                if let Some(library) = library {
                    if role == crate::link_radio::LinkRole::Host {
                        invited = Some(mismatch);
                        continue;
                    }
                    if let Some(follow) = find_game(&peer, library, cancel) {
                        link.follow = Some(follow);
                        return Ok(());
                    }
                }
                link.send_before_close(refuse_packet(FollowRefusal::MissingRom).to_vec());
                return Err(io::Error::new(io::ErrorKind::InvalidData, mismatch));
            }
            if is_ping(&packet) {
                link.send(NETPACKET_RELIABLE, &pong_packet());
            } else if decode_refuse(&packet).is_some() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, invited.unwrap_or("game")));
            }
        } else if link.is_closed() {
            let kind = if invited.is_some() { io::ErrorKind::ConnectionAborted } else { io::ErrorKind::UnexpectedEof };
            return Err(io::Error::new(kind, "peer closed"));
        }
        if began.elapsed() > Duration::from_secs(15) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, invited.unwrap_or("protocol")));
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link_radio::LinkRole;
    use crate::link_start::{LinkFail, LinkProgress, LinkStarter};
    use std::net::TcpListener;

    fn pair(
        left: (&[u8], Platform, Core),
        right: (&[u8], Platform, Core),
    ) -> (Result<TcpLink, LinkFail>, Result<TcpLink, LinkFail>) {
        let dir = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let start = |role, (bytes, p, c): (&[u8], Platform, Core), name: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            LinkStarter::for_cart(role, port, path, p, c, name.to_string(), None)
        };
        let mut host = start(LinkRole::Host, left, "中文名.gba");
        let mut join = start(LinkRole::Join, right, "other name.gba");
        let done = |starter: &mut LinkStarter| {
            let now = Instant::now();
            loop {
                match starter.poll() {
                    Some(LinkProgress::Ready(link)) => return Ok(link),
                    Some(LinkProgress::Failed(why)) => return Err(why),
                    _ => {}
                }
                assert!(now.elapsed() < Duration::from_secs(8));
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        (done(&mut host), done(&mut join))
    }

    #[test]
    fn both_sessions_verify_content_and_exchange_a_game_packet() {
        for (platform, core) in [
            (Platform::Gba, Core::Gpsp),
            (Platform::Gba, Core::Mgba),
            (Platform::Gb, Core::Mgba),
            (Platform::Gbc, Core::Mgba),
        ] {
            let (h, j) = pair((b"abc", platform, core), (b"abc", platform, core));
            let (mut h, mut j) = (h.unwrap(), j.unwrap());
            assert_eq!(h.peer_game.as_deref(), Some("other name.gba"));
            assert_eq!(j.peer_game.as_deref(), Some("中文名.gba"));
            let frame = crate::cable::encode(3, slot_retro::ButtonMask(7));
            h.send(NETPACKET_RELIABLE, &frame);
            let start = Instant::now();
            loop {
                if let Some(received) = j.try_recv() {
                    assert_eq!(received, &frame);
                    break;
                }
                assert!(start.elapsed() < Duration::from_secs(2));
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }

    #[test]
    fn incompatible_rom_platform_or_core_never_reaches_the_core() {
        let local = (&b"abc"[..], Platform::Gb, Core::Mgba);
        for (remote, error) in [
            (
                (&b"abd"[..], Platform::Gb, Core::Mgba),
                LinkFail::GameMismatch,
            ),
            (
                (&b"abc"[..], Platform::Gbc, Core::Mgba),
                LinkFail::GameMismatch,
            ),
            (
                (&b"abc"[..], Platform::Gb, Core::Gpsp),
                LinkFail::CoreMismatch,
            ),
        ] {
            let (h, j) = pair(local, remote);
            assert_eq!(h.err(), Some(error));
            assert_eq!(j.err(), Some(error));
        }
    }
    #[test]
    fn native_control_packets_never_enter_the_cores_inbox() {
        use std::io::{Read, Write};
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut link = TcpLink::join("127.0.0.1", listener.local_addr().unwrap().port()).unwrap();
        let mut peer = listener.accept().unwrap().0;
        let send = |peer: &mut std::net::TcpStream, bytes: &[u8]| {
            peer.write_all(&(bytes.len() as u16).to_be_bytes()).unwrap();
            peer.write_all(bytes).unwrap();
        };
        let mut clock = [0u8; 11];
        clock[0] = 0x1b;
        clock[1..9].copy_from_slice(&172800i64.to_le_bytes());
        clock[9..].copy_from_slice(&480i16.to_le_bytes());
        send(&mut peer, &clock);
        std::thread::sleep(Duration::from_millis(10)); // Exercise the pre-activation inbox too.
        let control = link.activate_room();
        send(&mut peer, &[0x13]); // ping, answered even between game frames
        send(&mut peer, &[0x11]); // game end
        send(&mut peer, &[0x1c]); // resync
        send(&mut peer, &[0x13, 0x21, 0x43]); // same prefix, ordinary payload
        let start = Instant::now();
        loop {
            if let Some(packet) = link.try_recv() {
                assert_eq!(packet, vec![0x13, 0x21, 0x43]);
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(2));
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(control.take_resync());
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut pong = [0; 3];
        peer.read_exact(&mut pong).unwrap();
        assert_eq!(pong, [0, 1, 0x14]);
    }
}
