use super::*;
use std::{
    fs, io,
    net::Ipv4Addr,
    os::unix::net::UnixDatagram,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender},

    },
    thread,
    time::{Duration, Instant},
};
type Result<T> = io::Result<T>;
fn err(s: &str) -> io::Error {
    io::Error::other(s)
}

fn active(stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Acquire) {
        Err(err("Exited network settings"))
    } else {
        Ok(())
    }
}
fn renew_lease(stop: &AtomicBool) -> Result<()> {
    let mut dhcp = Command::new("udhcpc")
        .args(["-i", "wlan0", "-t", "4", "-T", "2", "-n", "-q"])
        .stdout(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(status) = dhcp.try_wait()? {
            if !status.success() {
                return Err(err("Could not obtain IP address"));
            }
            break;
        }
        if active(stop).is_err() || Instant::now() > deadline {
            let _ = dhcp.kill();
            let _ = dhcp.wait();
            return Err(err("IP address request cancelled or timed out"));
        }
        thread::sleep(Duration::from_millis(150));
    }
    Ok(())
}
struct Lease {
    root: PathBuf,
}
impl Drop for Lease {
    fn drop(&mut self) {
        let _ = Command::new("/bin/sh")
            .arg(self.root.join("System/ayaspace/wifi.sh"))
            .arg("stop")
            .arg(&self.root)
            .status();
    }
}
struct Radio {
    socket: UnixDatagram,
    _socket_dir: tempfile::TempDir,
    profiles: PathBuf,
    transient: Vec<u32>,
}
impl Radio {
    fn rpc(&self, cmd: &str) -> Result<String> {
        self.socket.send(cmd.as_bytes())?;
        let mut buf = vec![0; 65536];
        let n = self.socket.recv(&mut buf)?;
        Ok(String::from_utf8_lossy(&buf[..n])
            .trim_end_matches('\n')
            .to_string())
    }
    fn ok(&self, cmd: &str) -> Result<()> {
        if self.rpc(cmd)? == "OK" {
            Ok(())
        } else {
            Err(err("Wireless service could not apply network settings"))
        }
    }
    fn status(&self) -> Result<(Option<u32>, Option<Vec<u8>>, bool)> {
        let s = self.rpc("STATUS")?;
        let field = |key: &str| s.lines().find_map(|l| l.strip_prefix(key));
        if field("wpa_state=") != Some("COMPLETED") {
            return Ok((None, None, false));
        }
        let ip = field("ip_address=")
            .and_then(|v| v.parse::<Ipv4Addr>().ok())
            .is_some_and(|ip| !ip.is_unspecified());
        Ok((
            field("id=").and_then(|v| v.parse().ok()),
            field("ssid=").and_then(unescape),
            ip,
        ))
    }
    fn current(&self) -> Option<Vec<u8>> {
        self.status()
            .ok()
            .and_then(|(_, s, ip)| if ip { s } else { None })
    }
    fn list(&self) -> Result<Vec<(u32, Vec<u8>, bool)>> {
        Ok(self
            .rpc("LIST_NETWORKS")?
            .lines()
            .skip(1)
            .filter_map(|line| {
                let mut f = line.split('\t');
                let id = f.next()?.parse().ok()?;
                let ssid = unescape(f.next()?)?;
                f.next()?;
                Some((id, ssid, !f.next()?.contains("DISABLED")))
            })
            .collect())
    }
    fn saved_file(&self, n: &Network) -> PathBuf {
        self.profiles.join(n.profile_name())
    }
    fn listed(&self, n: &Network, list: &[(u32, Vec<u8>, bool)]) -> Option<u32> {
        list.iter()
            .filter(|(_, s, _)| s == &n.ssid)
            .find_map(|(id, _, _)| {
                let km = self.rpc(&format!("GET_NETWORK {id} key_mgmt")).ok()?;
                let matches = match n.security {
                    Security::Psk => km.contains("PSK"),
                    Security::Open => km == "NONE",
                    Security::Other => false,
                };
                matches.then_some(*id)
            })
    }
    fn scan(&self, stop: &AtomicBool) -> Result<Vec<Network>> {
        let sub = self.subscribe()?;
        let response = self.rpc("SCAN")?;
        if response != "OK" && !response.starts_with("FAIL-BUSY") {
            return Err(err("Search failed; please scan again"));
        }
        let until = Instant::now() + Duration::from_secs(12);
        let mut buf = [0; 2048];
        while Instant::now() < until {
            active(stop)?;
            if let Ok(n) = sub.0.recv(&mut buf) {
                let event = String::from_utf8_lossy(&buf[..n]);
                if event.contains("CTRL-EVENT-SCAN-RESULTS") {
                    break;
                }
                if event.contains("CTRL-EVENT-SCAN-FAILED") {
                    return Err(err("Wi-Fi scan failed; please retry"));
                }
            }
        }
        let mut nets = parse_scan(&self.rpc("SCAN_RESULTS")?);
        let ids = self.list()?;
        for n in &mut nets {
            n.known = n.security != Security::Other
                && (self.saved_file(n).is_file() || self.listed(n, &ids).is_some());
        }
        Ok(nets)
    }
    fn subscribe(&self) -> Result<(UnixDatagram, tempfile::TempDir)> {
        let dir = tempfile::tempdir()?;
        let s = UnixDatagram::bind(dir.path().join("scan"))?;
        s.connect(
            self.socket
                .peer_addr()?
                .as_pathname()
                .ok_or_else(|| err("Wireless service not found"))?,
        )?;
        s.set_read_timeout(Some(Duration::from_millis(350)))?;
        s.send(b"ATTACH")?;
        let mut b = [0; 32];
        let n = s.recv(&mut b)?;
        if !b[..n].starts_with(b"OK") {
            return Err(err("Cannot listen to scan results"));
        }
        Ok((s, dir))
    }
    fn build_network(&mut self, n: &Network, key: &str) -> Result<u32> {
        let id: u32 = self
            .rpc("ADD_NETWORK")?
            .parse()
            .map_err(|_| err("Cannot add wireless network"))?;
        self.transient.push(id);
        let result: Result<u32> = (|| {
            self.ok(&format!("SET_NETWORK {id} ssid {}", hex(&n.ssid)))?;
            self.ok(&format!(
                "SET_NETWORK {id} key_mgmt {}",
                if n.security == Security::Open {
                    "NONE"
                } else {
                    "WPA-PSK"
                }
            ))?;
            if n.security == Security::Psk {
                if key.len() != 64 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
                    return Err(err("Saved network info invalid; re-enter password"));
                }
                self.ok(&format!("SET_NETWORK {id} psk {key}"))?;
            }
            Ok(id)
        })();
        if result.is_err() {
            self.remove(id);
        }
        result
    }
    fn remove(&mut self, id: u32) {
        let _ = self.rpc(&format!("REMOVE_NETWORK {id}"));
        self.transient.retain(|n| *n != id);
    }
    fn wait_for(&self, id: u32, ssid: Option<&[u8]>, stop: &AtomicBool) -> Result<()> {
        let until = Instant::now() + Duration::from_secs(18);
        loop {
            active(stop)?;
            let (associated, name, _) = self.status()?;
            if associated == Some(id) && ssid.is_none_or(|s| name.as_deref() == Some(s)) {
                return Ok(());
            }
            if Instant::now() >= until {
                return Err(err("Connection failed; check password or signal and retry"));
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
    fn remember(&self, path: &Path) -> Result<()> {
        let preferred = self.profiles.join("preferred");
        let name = path.file_name().unwrap().as_encoded_bytes();
        if fs::read(&preferred).ok().as_deref() != Some(name) {
            slot_store::atomic_write(&preferred, name)?;
        }
        Ok(())
    }
    fn join(&mut self, n: &Network, password: Option<String>, stop: &AtomicBool) -> Result<()> {
        active(stop)?;
        if n.security == Security::Other {
            return Err(err("Authentication method not supported"));
        }
        let path = self.saved_file(n);
        let fresh_password = password.is_some();
        let key = match password {
            Some(p) => Some(
                derive_psk(&p, &n.ssid)
                    .ok_or_else(|| err("Password must be 8–63 characters or a 64-digit hex key"))?,
            ),
            None => match fs::read_to_string(&path) {
                Ok(k) => Some(k),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e),
            },
        };
        let (before, before_ssid, ip) = self.status()?;
        let existing = self.listed(n, &self.list()?);
        if before_ssid.as_ref() == Some(&n.ssid)
            && ip
            && existing.is_some()
            && existing == before
            && !fresh_password
        {
            fs::create_dir_all(&self.profiles)?;
            return self.remember(&path);
        }
        let (id, new) = match (&key, existing) {
            (None, Some(id)) => (id, false),
            (None, None) if n.security == Security::Psk => return Err(err("Enter the Wi-Fi password first")),
            (v, _) => (self.build_network(n, v.as_deref().unwrap_or(""))?, true),
        };
        let result: Result<()> = (|| {
            self.ok(&format!("SELECT_NETWORK {id}"))?;
            self.wait_for(id, Some(&n.ssid), stop)?;
            // A previous AP may also use 192.168.1.x. Acquire a lease on the selected AP.
            let _ = Command::new("ip")
                .args(["-4", "addr", "flush", "dev", "wlan0"])
                .status();
            renew_lease(stop)?;
            if self.current().as_deref() != Some(&n.ssid) {
                return Err(err("Network changed; select again"));
            }
            fs::create_dir_all(&self.profiles)?;
            if let Some(k) = &key {
                slot_store::atomic_write(&path, k.as_bytes())?;
            } else if n.security == Security::Open {
                slot_store::atomic_write(&path, b"")?;
            }
            self.remember(&path)
        })();
        if result.is_err() {
            if new {
                self.remove(id);
            }
            if let Some(prev) = before {
                if self.ok(&format!("SELECT_NETWORK {prev}")).is_ok()
                    && ip
                    && self.wait_for(prev, before_ssid.as_deref(), stop).is_ok()
                {
                    let _ = renew_lease(stop);
                }
            }
        }
        result
    }
}
pub(super) fn run(
    root: PathBuf,
    requests: Receiver<Request>,
    out: &Sender<Event>,
    stop: &AtomicBool,ticket:u64,
) -> Result<()> {
    let _guard=crate::wlan_power::lock();
    active(stop)?;
    crate::wlan_power::enable(&root,ticket)?;
    active(stop)?;
    let helper = root.join("System/ayaspace/wifi.sh");
    let prepared = Command::new("/bin/sh")
        .arg(helper)
        .arg("start")
        .arg(&root)
        .output()?;
    if !prepared.status.success() {
        return Err(err("Cannot bring up wlan0; scan again"));
    }
    let _lease = Lease { root: root.clone() };
    active(stop)?;
    let ctrl = String::from_utf8_lossy(&prepared.stdout);
    let ctrl = Path::new(ctrl.trim());
    let dir = tempfile::tempdir()?;
    let socket = UnixDatagram::bind(dir.path().join("wpa"))?;
    socket.connect(ctrl.join("wlan0"))?;
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut radio = Radio {
        socket,
        _socket_dir: dir,
        profiles: root.join("Config/ayaspace/wifi"),
        transient: vec![],
    };
    let mut cmd = Some(Request::Scan);
    let mut auto = true;
    let mut current = None;
    loop {
        active(stop)?;
        if let Some(req) = cmd.take() {
            let result: Result<()> = (|| {
                match req {
                    Request::Scan => {
                        let _ = out.send(Event::Status("Scanning nearby Wi-Fi…".into()));
                        let nets = radio.scan(stop)?;
                        let existing = radio.current();
                        let preferred = fs::read_to_string(radio.profiles.join("preferred"))
                            .unwrap_or_default();
                        let candidate = automatic(&nets, &preferred, existing.is_some()).cloned();
                        let _ = out.send(Event::Networks(nets));
                        if auto {
                            if let Some(n) = candidate {
                                let _ = out.send(Event::Status(format!("Connecting to {}", n.name())));
                                radio.join(&n, None, stop)?;
                            }
                        }
                    }
                    Request::Join(n, p) => {
                        let _ = out.send(Event::Status(format!("Connecting to {}", n.name())));
                        radio.join(&n, p, stop)?;
                    }
                }
                Ok(())
            })();
            auto = false;
            current = radio.current();
            let _ = out.send(Event::Current(current.clone()));
            let _ = out.send(match result {
                Ok(()) => Event::Ready,
                Err(e) => Event::Failed(e.to_string()),
            });
        }
        match requests.recv_timeout(Duration::from_secs(1)) {
            Ok(req) => cmd = Some(req),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Err(RecvTimeoutError::Timeout) => {
                let now = radio.current();
                if now != current {
                    current = now;
                    let _ = out.send(Event::Current(current.clone()));
                }
            }
        }
    }
}
