use super::*;
use crate::museum_wifi::{self as wifi, Event, Network, Request, Security, Worker};

const KEYS: [&[&str]; 3] = [
    &["abcdefghij", "klmnopqrst", "uvwxyz0123", "456789 -_."],
    &["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ0123", "456789 -_."],
    &[
        "0123456789",
        "!@#$%^&*()",
        "-_=+[]{}|~",
        ";:'\",.<>/?",
        "\\` ",
    ],
];
const CONTROLS: [&str; 4] = ["Delete", "Page", "Connect", "Back"];
#[derive(Default)]
pub(super) struct WifiMenu {
    pub(super) labels: Option<usize>,
    pub(super) linksave: bool,
    pub(super) game_link: bool,
    pub(super) lan_saves: bool,
    worker: Option<Worker>,
    busy: bool,
    enter_on_ready: bool,
    info: String,
    networks: Vec<Network>,
    current: Option<Vec<u8>>,
    selected: Option<Network>,
    password: String,
    page: usize,
    column: usize,
}
impl WifiMenu {
    pub(super) fn name(&self) -> String {
        self.current
            .as_deref()
            .map(wifi::display)
            .unwrap_or_else(|| "Not connected".into())
    }
    fn ask(&mut self, req: Request, advance: bool) {
        if self.worker.as_ref().is_some_and(|w| w.ask(req)) {
            self.busy = true;
            self.enter_on_ready = advance;
            self.info = "Processing…".into();
        }
    }
}
impl App {
    pub(super) fn close_transfer_radio(&mut self){self.wifi=WifiMenu::default();self.museum=None;self.pegasus=None;self.pegasus_target=false;}
    pub(super) fn wifi_connected(&self) -> bool {
        self.wifi.current.is_some() && !self.wifi.busy
    }
    pub(super) fn show_wifi_settings(&mut self) {
        self.wifi.enter_on_ready = false;
        if !self.wifi.busy {
            self.wifi.ask(Request::Scan, false);
        }
        self.utility = Some((56, 0));
    }
    pub(super) fn wifi_start(&mut self) {
        self.wifi = WifiMenu::default();
        self.wifi.worker = self.root().map(|r| Worker::start(r.to_owned()));
        self.wifi.busy = true;
        self.wifi.enter_on_ready = true;
        self.wifi.info = "Enabling Wi-Fi…".into();
        self.utility = Some((56, 0));
    }
    pub(super) fn open_link_wifi(&mut self) {
        self.wifi_start();
        self.wifi.game_link = true;
    }

    pub(super) fn wifi_poll(&mut self) {
        if self.wifi.worker.is_none() {
            return;
        }
        let transferring = matches!(self.phase, Phase::QuickMenu { .. })
            && (matches!(self.utility, Some((50..=58 | 60 | 62 | 64, _)))
                || (self.wifi.labels.is_some() && matches!(self.utility, Some((11, _)))));
        let linking = self.wifi.game_link && self.link_same_wifi
            && (matches!(self.utility, Some((6..=10 | 56..=58, _)))
                || self.game_menu.is_some() || self.starting.is_some()
                || self.link_active() || self.follow_target.is_some() || self.reload.is_some());
        if !transferring && !linking {
            self.close_transfer_radio();
            return;
        }
        while let Some(event) = self.wifi.worker.as_ref().and_then(|w| w.rx.try_recv().ok()) {
            match event {
                Event::Status(s) => self.wifi.info = s,
                Event::Networks(n) => {
                    self.wifi.networks = n;
                    if matches!(self.utility, Some((56, _))) {
                        self.utility = Some((56, 0));
                    }
                }
                Event::Current(n) => {
                    if self.museum.as_ref().is_some_and(|job| !job.finished)
                        && self.wifi.current != n
                    {
                        self.museum = None;
                        self.save_notice = Some("Wi-Fi changed; recheck network and transfer status".into());
                        self.utility = Some((53, 0));
                    }
                    if self.pegasus.is_some() && self.wifi.current != n {
                        self.pegasus=None; self.utility=Some((56,0));
                    }
                    self.wifi.current = n;
                }
                Event::Ready => {
                    self.wifi.busy = false;
                    self.wifi.info = if self.wifi.current.is_none() && self.wifi.networks.is_empty()
                    {
                        "No network found; scan again".into()
                    } else {
                        String::new()
                    };
                    if self.wifi.enter_on_ready
                        && self.wifi.current.is_some()
                        && matches!(self.utility, Some((56, _)))
                    {
                        if let Some(index) = self.wifi.labels {
                            self.utility = Some((11, index));
                            if index < 2 {self.labels_input(index, Action::Insert);}
                        } else if self.wifi.lan_saves {
                            self.open_lan_connected();
                        } else if self.wifi.game_link {
                            self.utility = None;
                            self.open_game_menu();
                        } else if self.wifi.linksave { self.start_linksave(); } else if self.pegasus_target {self.open_pegasus(None)} else {self.open_museum_grid(None)}
                    }
                    self.wifi.enter_on_ready = false;
                }
                Event::Failed(s) => {
                    self.wifi.busy = false;
                    self.wifi.enter_on_ready = false;
                    self.wifi.info = s;
                }
            }
        }
    }
    pub(super) fn wifi_rows(&self, kind: u8, index: usize) -> (String, Vec<String>, usize) {
        let w = &self.wifi;
        if kind == 57 {
            let layout = KEYS[w.page];
            let mut rows = Vec::new();
            for (i, row) in layout.iter().enumerate() {
                let chars = row
                    .chars()
                    .enumerate()
                    .map(|(j, c)| {
                        let c = if c == ' ' { '␣' } else { c };
                        if i == index && j == w.column {
                            format!("[{c}]")
                        } else {
                            c.to_string()
                        }
                    })
                    .collect::<Vec<_>>();
                rows.push(chars.join("  "));
            }
            rows.push(
                CONTROLS
                    .iter()
                    .enumerate()
                    .map(|(j, c)| {
                        if index == layout.len() && w.column == j {
                            format!("[{c}]")
                        } else {
                            c.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("    "),
            );
            let heading = if w.info.is_empty() {
                format!("Enter password · {} chars", w.password.len())
            } else {
                w.info.clone()
            };
            return (heading, rows, index);
        }
        if kind == 58 {
            let Some(n) = &w.selected else {
                return ("Wi-Fi".into(), vec![], 0);
            };
            let rows = if n.security == Security::Psk && n.known {
                vec!["Use remembered password", "Re-enter password"]
            } else if n.security == Security::Psk {
                vec!["Enter password to connect"]
            } else if n.security == Security::Open {
                vec!["Connect to this open network"]
            } else {
                vec!["Authentication method not supported"]
            };
            return (
                n.name(),
                rows.into_iter().map(str::to_owned).collect(),
                index,
            );
        }
        let mut rows = vec!["Rescan nearby networks".into()];
        for n in &w.networks {
            let tag = if w.current.as_deref() == Some(&n.ssid) {
                "Connected"
            } else if n.known {
                "Remembered"
            } else {
                match n.security {
                    Security::Open => "Open",
                    Security::Psk => "Password Required",
                    Security::Other => "Unsupported",
                }
            };
            rows.push(format!("{} · {tag}", n.name()));
        }
        let title = if w.info.is_empty() {
            format!("Connect Wi-Fi · {}", w.name())
        } else {
            w.info.clone()
        };
        (title, rows, index)
    }
    pub(super) fn wifi_input(&mut self, kind: u8, index: usize, action: Action) {
        if matches!(action, Action::QuickMenu | Action::GbaDown(Btn::B)) {
            self.wifi.enter_on_ready = false;
            self.wifi.password.clear();
            self.wifi.info = if self.wifi.busy {
                self.wifi.info.clone()
            } else {
                String::new()
            };
            if kind == 56 && self.wifi.lan_saves {
                self.close_transfer_radio();
                self.utility = Some((63, 1));
                return;
            }
            if kind == 56 && self.wifi.game_link {
                self.close_transfer_radio();
                self.utility = Some((7, 1));
                return;
            }
            if kind == 56 && self.wifi.linksave {
                self.close_transfer_radio();
                self.finish_linksave();
                return;
            }
            if kind == 56 && self.wifi.labels.is_some() {
                self.close_transfer_radio();
                self.utility = Some((11, 0));
                return;
            }
            self.utility = Some((if kind == 56 && self.pegasus_target { 59 } else if kind == 56 { 50 } else { 56 }, 0));
            return;
        }
        let Action::GbaDown(btn) = action else { return };
        if self.wifi.busy {
            return;
        }
        if kind == 57 {
            self.wifi_key(index, btn);
            return;
        }
        let count = if kind == 56 {
            1 + self.wifi.networks.len()
        } else {
            self.wifi_rows(kind, 0).1.len()
        };
        match btn {
            Btn::Up | Btn::Down => {
                self.utility = Some((
                    kind,
                    (index + if btn == Btn::Down { 1 } else { count - 1 }) % count,
                ))
            }
            Btn::A if kind == 56 && index == 0 => {
                if self
                    .wifi
                    .worker
                    .as_ref()
                    .is_none_or(|w| !w.ask(Request::Scan))
                {
                    let (linksave, game_link, lan_saves) = (self.wifi.linksave, self.wifi.game_link, self.wifi.lan_saves);
                    self.wifi_start();
                    self.wifi.linksave = linksave;
                    self.wifi.game_link = game_link;
                    self.wifi.lan_saves = lan_saves;
                } else {
                    self.wifi.busy = true;
                    self.wifi.info = "Scanning…".into();
                    self.wifi.enter_on_ready = self.wifi.game_link || self.wifi.lan_saves;
                }
            }
            Btn::A if kind == 56 => {
                self.wifi.selected = self.wifi.networks.get(index - 1).cloned();
                self.utility = Some((58, 0));
            }
            Btn::A => {
                let Some(n) = self.wifi.selected.clone() else {
                    return;
                };
                if n.security == Security::Other {
                    return;
                }
                if n.security == Security::Psk && (!n.known || index == 1) {
                    self.wifi.password.clear();
                    self.wifi.info = String::new();
                    self.wifi.page = 0;
                    self.wifi.column = 0;
                    self.utility = Some((57, 0));
                } else {
                    self.wifi_join(n, None);
                }
            }
            _ => {}
        }
    }
    fn wifi_join(&mut self, n: Network, password: Option<String>) {
        self.wifi.ask(Request::Join(n, password), true);
        self.utility = Some((56, 0));
    }
    fn wifi_key(&mut self, row: usize, btn: Btn) {
        let w = &mut self.wifi;
        let keys = KEYS[w.page];
        let last = keys.len();
        let width = |r: usize| keys.get(r).map_or(4, |s| s.len());
        match btn {
            Btn::Left | Btn::Right => {
                let cols = width(row);
                w.column = (w.column + if btn == Btn::Right { 1 } else { cols - 1 }) % cols;
            }
            Btn::Up | Btn::Down => {
                let next = (row + if btn == Btn::Down { 1 } else { last }) % (last + 1);
                w.column = w.column.min(width(next) - 1);
                self.utility = Some((57, next));
            }
            Btn::A if row < last => {
                if w.password.len() < 64 {
                    w.password.push(keys[row].as_bytes()[w.column] as char);
                }
                w.info.clear();
            }
            Btn::X => {
                w.password.pop();
                w.info.clear();
            }
            Btn::Y => {
                w.page = (w.page + 1) % KEYS.len();
                w.column = 0;
                self.utility = Some((57, 0));
            }
            Btn::A if w.column == 0 => {
                w.password.pop();
                w.info.clear();
            }
            Btn::A if w.column == 1 => {
                w.page = (w.page + 1) % KEYS.len();
                w.column = 0;
                self.utility = Some((57, 0));
            }
            Btn::A if w.column == 3 => {
                w.password.clear();
                w.info.clear();
                self.utility = Some((56, 0));
            }
            Btn::A | Btn::Start => {
                if !(8..=63).contains(&w.password.len())
                    && !(w.password.len() == 64
                        && w.password.bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    w.info = "Password must be 8–63 chars or 64-digit hex".into();
                    return;
                }
                if let Some(n) = w.selected.clone() {
                    let p = std::mem::take(&mut w.password);
                    self.wifi_join(n, Some(p));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wifi_remembered_then_manual_switch() {
        let root=std::env::temp_dir();
        let cart=Cart{platform:Platform::Gba,stem:"Test".into(),rom:root.join("测试.gba"),label:None,title:String::new(),code:String::new(),shell:None};
        let mut app=App::new(vec![cart]);
        app.root=Some(root);
        app.phase = Phase::QuickMenu {
            row: QuickRow::PhoneTransfer,
        };
        let (worker, events, requests) = Worker::simulated();
        app.wifi.worker = Some(worker);
        app.wifi.enter_on_ready = true;
        app.utility = Some((56, 0));
        let home = Network {
            ssid: b"Home".to_vec(),
            security: Security::Psk,
            known: true,
            level: -30,
        };
        let target = Network {
            ssid: b"Pocket".to_vec(),
            security: Security::Psk,
            known: false,
            level: -55,
        };
        let scan = vec![home.clone(), target.clone()];
        assert!(wifi::automatic(&scan, &target.profile_name(), true).is_none());
        assert_eq!(wifi::automatic(&scan, "", false).unwrap().ssid, home.ssid);
        let mut remembered = scan.clone();
        remembered[1].known = true;
        assert_eq!(
            wifi::automatic(&remembered, &target.profile_name(), true)
                .unwrap()
                .ssid,
            target.ssid
        );
        events.send(Event::Networks(scan.clone())).unwrap();
        events
            .send(Event::Current(Some(home.ssid.clone())))
            .unwrap();
        events.send(Event::Ready).unwrap();
        app.wifi_poll();
        assert!(app.museum_grid().is_some());
        app.phone_input(55,0,Action::GbaDown(Btn::B));
        assert_eq!(app.utility, Some((50, 0)));
        assert!(app.phone_rows(50, 0).0.contains("Home"));
        app.phone_input(50, 1, Action::GbaDown(Btn::A));
        assert!(matches!(requests.recv().unwrap(), Request::Scan));
        events.send(Event::Networks(scan)).unwrap();
        events.send(Event::Ready).unwrap();
        app.wifi_poll();
        assert_eq!(app.utility, Some((56, 0)));
        app.wifi_input(56, 2, Action::GbaDown(Btn::A));
        app.wifi_input(58, 0, Action::GbaDown(Btn::A));
        assert_eq!(app.utility, Some((57, 0)));
        for _ in 0..8 {
            app.wifi_input(57, 0, Action::GbaDown(Btn::A));
        }
        assert!(!app.wifi_rows(57, 0).0.contains("aaaaaaaa"));
        app.wifi_input(57, 0, Action::GbaDown(Btn::Start));
        assert!(
            matches!(requests.recv().unwrap(),Request::Join(n,Some(p)) if n.ssid==target.ssid && p=="aaaaaaaa")
        );
        events.send(Event::Failed("Connection failed".into())).unwrap();
        app.wifi_poll();
        assert_eq!(app.utility, Some((56, 0)));
        assert!(app.wifi_rows(56, 0).0.contains("Connection failed"));
        app.wifi_join(target.clone(), Some("different-pass".into()));
        events
            .send(Event::Current(Some(target.ssid.clone())))
            .unwrap();
        events.send(Event::Ready).unwrap();
        app.wifi_poll();
        assert!(app.museum_grid().is_some());
        app.phone_input(55,0,Action::GbaDown(Btn::B));
        assert_eq!(app.utility, Some((50, 0)));
        assert!(app.phone_rows(50, 0).0.contains("Pocket"));
        let chars: std::collections::BTreeSet<_> = KEYS
            .iter()
            .flat_map(|p| p.iter().flat_map(|r| r.bytes()))
            .collect();
        assert_eq!(chars, (32u8..=126).collect());
    }
    #[test]
    fn label_wifi_returns_to_labels_and_closes_on_back() {
        let mut app = App::new(Vec::new());
        app.phase = Phase::QuickMenu { row: QuickRow::LabelDownloads };
        let (worker, events, _requests) = Worker::simulated();
        app.wifi.worker = Some(worker);
        app.wifi.labels = Some(2);
        app.wifi.enter_on_ready = true;
        app.utility = Some((56, 0));
        events.send(Event::Current(Some(b"Home".to_vec()))).unwrap();
        events.send(Event::Ready).unwrap();
        app.wifi_poll();
        assert_eq!(app.utility, Some((11, 2)));
        app.wifi_poll();
        assert!(app.wifi_connected());
        app.labels_input(2, Action::GbaDown(Btn::B));
        assert!(app.utility.is_none());
        assert!(app.wifi.worker.is_none());
    }}
