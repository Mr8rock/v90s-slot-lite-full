use sha1::{Digest, Sha1};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Security {
    Open,
    Psk,
    Other,
}
#[derive(Clone, Debug)]
pub struct Network {
    pub ssid: Vec<u8>,
    pub security: Security,
    pub known: bool,
    pub(crate) level: i32,
}
impl Network {
    pub(crate) fn profile_name(&self) -> String {
        format!(
            "{}-{}",
            hex(&self.ssid),
            if self.security == Security::Open {
                "open"
            } else {
                "psk"
            }
        )
    }
    pub fn name(&self) -> String {
        display(&self.ssid)
    }
}
// The scan list is already ordered by signal strength.
pub(crate) fn automatic<'a>(
    scan: &'a [Network],
    preferred: &str,
    connected: bool,
) -> Option<&'a Network> {
    scan.iter()
        .filter(|n| n.known)
        .find(|n| n.profile_name() == preferred)
        .or_else(|| {
            if connected {
                None
            } else {
                scan.iter().find(|n| n.known)
            }
        })
}
pub fn display(ssid: &[u8]) -> String {
    String::from_utf8_lossy(ssid)
        .chars()
        .map(|c| if c.is_control() { '�' } else { c })
        .collect()
}
pub(crate) fn hex(raw: &[u8]) -> String {
    raw.iter().map(|b| format!("{b:02x}")).collect()
}
// wpa_supplicant returns printf_encode() text, including escaped UTF-8 bytes.
pub(crate) fn unescape(s: &str) -> Option<Vec<u8>> {
    let mut it = s.bytes();
    let mut raw = Vec::new();
    while let Some(c) = it.next() {
        raw.push(if c != b'\\' {
            c
        } else {
            match it.next()? {
                b'x' => {
                    let h = (it.next()? as char).to_digit(16)?;
                    let l = (it.next()? as char).to_digit(16)?;
                    (h * 16 + l) as u8
                }
                b'\\' => b'\\',
                b'"' => b'"',
                b'n' => b'\n',
                b'r' => b'\r',
                b't' => b'\t',
                b'e' => 27,
                _ => return None,
            }
        });
    }
    (1..=32).contains(&raw.len()).then_some(raw)
}
pub(crate) fn parse_scan(s: &str) -> Vec<Network> {
    let mut networks = Vec::<Network>::new();
    for line in s.lines().skip(1) {
        let fields: Vec<_> = line.splitn(5, '\t').collect();
        let [_, _, level, flags, name] = fields.as_slice() else {
            continue;
        };
        let Some(ssid) = unescape(name) else { continue };
        let Ok(level) = level.parse() else { continue };
        let security = if flags.contains("PSK") {
            Security::Psk
        } else if flags.contains("[ESS]")
            && !["WPA", "WEP", "RSN", "OWE", "SAE", "EAP", "PRIVACY"]
                .iter()
                .any(|tag| flags.contains(tag))
        {
            Security::Open
        } else {
            Security::Other
        };
        if let Some(ap) = networks
            .iter_mut()
            .find(|n| n.ssid == ssid && n.security == security)
        {
            ap.level = ap.level.max(level);
        } else {
            networks.push(Network {
                ssid,
                security,
                known: false,
                level,
            });
        }
    }
    networks.sort_by_key(|n| std::cmp::Reverse(n.level));
    networks
}
// WPA-PSK uses PBKDF2-HMAC-SHA1, 4096 iterations. Retain the derived key only.
pub(crate) fn derive_psk(pass: &str, ssid: &[u8]) -> Option<String> {
    if pass.len() == 64 && pass.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Some(pass.to_ascii_lowercase());
    }
    if !(8..=63).contains(&pass.len()) || !pass.bytes().all(|c| (32..=126).contains(&c)) {
        return None;
    }
    let mut i = [0x36u8; 64];
    let mut o = [0x5cu8; 64];
    for (at, b) in pass.bytes().enumerate() {
        i[at] ^= b;
        o[at] ^= b;
    }
    let mut inner = Sha1::new();
    inner.update(i);
    let mut outer = Sha1::new();
    outer.update(o);
    let mac = |data: &[u8]| {
        let mut h = inner.clone();
        h.update(data);
        let mut t = outer.clone();
        t.update(h.finalize());
        <[u8; 20]>::from(t.finalize())
    };
    let mut key = Vec::with_capacity(40);
    for block in 1u32..=2 {
        let mut salt = ssid.to_vec();
        salt.extend_from_slice(&block.to_be_bytes());
        let mut u = mac(&salt);
        let mut bytes = u;
        for _ in 1..4096 {
            u = mac(&u);
            for (a, b) in bytes.iter_mut().zip(u) {
                *a ^= b;
            }
        }
        key.extend(bytes);
    }
    Some(hex(&key[..32]))
}
#[derive(Clone)]
pub enum Request {
    Scan,
    Join(Network, Option<String>),
}
pub enum Event {
    Status(String),
    Networks(Vec<Network>),
    Current(Option<Vec<u8>>),
    Ready,
    Failed(String),
}
pub struct Worker {
    ticket:u64,
    pub rx: std::sync::mpsc::Receiver<Event>,
    tx: std::sync::mpsc::Sender<Request>,
    stopped: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Worker {
    #[cfg(test)]
    pub(crate) fn simulated() -> (
        Self,
        std::sync::mpsc::Sender<Event>,
        std::sync::mpsc::Receiver<Request>,
    ) {
        let (tx, requests) = std::sync::mpsc::channel();
        let (events, rx) = std::sync::mpsc::channel();
        (
            Self {
                tx,
                rx,
                stopped: Default::default(),ticket:0,
            },
            events,
            requests,
        )
    }
    pub fn start(root: std::path::PathBuf) -> Self {
        let (tx, requests) = std::sync::mpsc::channel();
        let (events, rx) = std::sync::mpsc::channel();
        let stopped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel = stopped.clone();
        let ticket=crate::wlan_power::claim(crate::wlan_power::Use::Transfer);
        std::thread::spawn(move || {
            #[cfg(target_os = "linux")]
            if let Err(e) = radio::run(root, requests, &events, &cancel,ticket) {
                let _ = events.send(Event::Failed(e.to_string()));
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (root, requests, cancel);
                let _ = events.send(Event::Failed("Requires RGSP wireless adapter".into()));
            }
            crate::wlan_power::release(ticket);
        });
        Self { rx, tx, stopped,ticket }
    }
    pub fn ask(&self, cmd: Request) -> bool {
        self.tx.send(cmd).is_ok()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stopped
            .store(true, std::sync::atomic::Ordering::Release);
        crate::wlan_power::release(self.ticket);
    }
}
#[cfg(target_os = "linux")]
#[path = "wifi_radio.rs"]
mod radio;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wpa_vector() {
        assert_eq!(
            derive_psk("password", b"IEEE").unwrap(),
            "f42c6fc52df0ebef9ebb4b90b38a5f902e83fe1b135a70e23aed762e9710a12e"
        );
    }
    #[test]
    fn scan_preserves_identity_and_security() {
        let nets=parse_scan("bssid / frequency / signal level / flags / ssid\na\t2412\t-70\t[WPA2-PSK-CCMP][ESS]\t\\xe5\\xae\\xb6\nb\t5100\t-40\t[WPA2-PSK-CCMP][ESS]\t\\xe5\\xae\\xb6\nc\t2400\t-35\t[ESS]\tGuest\nd\t2412\t-22\t[WPA2-EAP-CCMP][ESS]\tWork\ne\t2412\t-40\t[ESS]\t\n");
        assert_eq!(nets.len(), 3);
        assert_eq!(nets[0].security, Security::Other);
        assert_eq!(nets[1].security, Security::Open);
        assert_eq!(nets[2].name(), "Home");
        assert_eq!(nets[2].level, -40);
    }
}
