//! Same-Wi-Fi link discovery.
//!
//! In `Hotspot` mode the host creates the `slotlink` AP and the peer joins it,
//! so the host address is always `10.42.0.1`.  In `Wifi` mode both handhelds
//! stay on the user's router; the host listens on all interfaces and answers a
//! small UDP broadcast so the joiner can find its LAN address.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::link_net::Cancel;

const MAGIC: &[u8] = b"SLOTLINK?";
const REPLY: &[u8] = b"SLOTLINK!";
const POLL_MS: u64 = 120;
const BROADCAST_EVERY: Duration = Duration::from_millis(500);
const DISCOVERY_BOUND: Duration = Duration::from_secs(12);

/// The host address the peer should use. The source address of the UDP reply
/// is used, not anything in the packet, so a multi-homed host still answers
/// with the interface the joiner can reach.
pub fn discover(port: u16, cancel: &Cancel) -> Option<Ipv4Addr> {
    discover_at(SocketAddr::from((Ipv4Addr::BROADCAST, port)), cancel)
}

fn discover_at(target: SocketAddr, cancel: &Cancel) -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_broadcast(true).ok()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(POLL_MS)))
        .ok()?;
    let started = Instant::now();
    let mut next_send = Instant::now();
    let mut buf = [0u8; 64];
    loop {
        if cancel.is_cancelled() || started.elapsed() >= DISCOVERY_BOUND {
            return None;
        }
        if Instant::now() >= next_send {
            let _ = socket.send_to(MAGIC, target);
            next_send = Instant::now() + BROADCAST_EVERY;
        }
        match socket.recv_from(&mut buf) {
            Ok((len, from)) if len == REPLY.len() && &buf[..len] == REPLY => {
                if let std::net::IpAddr::V4(ip) = from.ip() {
                    return Some(ip);
                }
            }
            _ => {}
        }
    }
}

/// Spawn a tiny UDP responder. It stops when `cancel` is set; the TCP host
/// listener owns the same cancel flag, so the advertiser dies with the link.
pub fn advertise(port: u16, cancel: Cancel) {
    std::thread::spawn(move || {
        let Ok(socket) = UdpSocket::bind(("0.0.0.0", port)) else {
            eprintln!("slot: link Wi-Fi discovery port {port} unavailable");
            return;
        };
        let _ = socket.set_read_timeout(Some(Duration::from_millis(POLL_MS)));
        let mut buf = [0u8; 64];
        while !cancel.is_cancelled() {
            let Ok((len, from)) = socket.recv_from(&mut buf) else {
                continue;
            };
            if len == MAGIC.len() && &buf[..len] == MAGIC {
                let _ = socket.send_to(REPLY, from);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link_net::TcpLink;
    use crate::link_radio::LinkRole;
    use crate::link_room::{agree, GameStart};
    use std::net::TcpListener;

    #[test]
    fn discovery_reaches_the_tcp_cartridge_handshake() {
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = tcp.local_addr().unwrap().port();
        drop(tcp);
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let discovery_port = udp.local_addr().unwrap().port();
        drop(udp);
        let cancel = Cancel::new();
        advertise(discovery_port, cancel.clone());
        let host = discover_at(([127, 0, 0, 1], discovery_port).into(), &cancel).unwrap();
        let game = GameStart { platform: 0, core: 0, rom: [42; 32], name: "Test Cartridge".into() };
        let host_game = game.clone();
        let flag = cancel.clone();
        let thread = std::thread::spawn(move || {
            let mut tcp = TcpLink::host_until("0.0.0.0", port, Duration::from_secs(3), &flag).unwrap();
            agree(&mut tcp, &host_game, &flag, LinkRole::Host, None).unwrap();
            tcp
        });
        let mut peer = TcpLink::join_until(&host.to_string(), port, Duration::from_secs(3), &cancel).unwrap();
        agree(&mut peer, &game, &cancel, LinkRole::Join, None).unwrap();
        assert_eq!(thread.join().unwrap().peer_game.as_deref(), Some("Test Cartridge"));
        cancel.cancel();
    }

    #[test]
    fn refused_game_reaches_the_host_instead_of_waiting_again() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let cancel = Cancel::new();
        let flag = cancel.clone();
        let game = GameStart { platform: 0, core: 0, rom: [42; 32], name: "host".into() };
        let host = game.clone();
        let thread = std::thread::spawn(move || {
            let mut tcp = TcpLink::host_until("127.0.0.1", port, Duration::from_secs(3), &flag).unwrap();
            agree(&mut tcp, &host, &flag, LinkRole::Host, Some(&Vec::new())).unwrap_err()
        });
        let mut tcp = TcpLink::join_until("127.0.0.1", port, Duration::from_secs(3), &cancel).unwrap();
        let peer = GameStart { rom: [43; 32], ..game };
        assert!(agree(&mut tcp, &peer, &cancel, LinkRole::Join, Some(&Vec::new())).is_err());
        drop(tcp);
        let err = thread.join().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(err.to_string(), "game");
    }
}
