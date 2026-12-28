use super::*;
use crate::lan_saves::{self, Event, Input};

const SLOT_SYNC: u8 = 63;
const LAN: u8 = 64;

#[derive(Default)]
pub(super) struct LanMenu {
    job: Option<lan_saves::Job>,
    carts: Vec<Cart>,
    outgoing: Vec<usize>,
    screen: Screen,
    linkslot_peer: bool,
}

#[derive(Default)]
enum Screen {
    #[default]
    Pair,
    Connecting,
    Direction(std::net::IpAddr),
    Waiting(&'static str),
    Games,
    Confirm(String),
    Done(String),
}

impl App {
    pub(super) fn open_slot_sync(&mut self) {
        self.utility = Some((SLOT_SYNC, 0));
    }

    fn open_lan(&mut self) {
        self.lan_menu = LanMenu::default();
        #[cfg(feature = "device")]
        {
            self.wifi_start();
            self.wifi.lan_saves = true;
        }
        #[cfg(not(feature = "device"))]
        self.open_lan_connected();
    }

    pub(super) fn open_lan_connected(&mut self) {
        self.lan_menu.screen = Screen::Pair;
        self.utility = Some((LAN, 0));
    }

    pub(super) fn slot_sync_rows(&self, kind: u8, index: usize) -> (String, Vec<String>, usize) {
        if kind == SLOT_SYNC {
            return (
                "Sync with other Slot frontends".into(),
                vec!["Cloud Sync".into(), "LAN Sync".into()],
                index,
            );
        }
        let title = "LAN Sync";
        let menu = &self.lan_menu;
        let (title, rows) = match &menu.screen {
            Screen::Pair => (
                title.into(),
                vec![
                    "Create Connection".into(),
                    "Join Connection".into(),
                    format!(
                        "Peer · {}",
                        if menu.linkslot_peer {
                            "linkSlot"
                        } else {
                            "Slot Lite"
                        }
                    ),
                    "Change Wi-Fi".into(),
                ],
            ),
            Screen::Connecting => (title.into(), vec!["Looking for another handheld…".into()]),
            Screen::Direction(ip) => (
                format!("Connected to {ip}"),
                vec!["Export from Local".into(), "Import to Local".into()],
            ),
            Screen::Waiting(message) => (title.into(), vec![(*message).into()]),
            Screen::Games => {
                let start = index / 5 * 5;
                let rows = menu
                    .outgoing
                    .iter()
                    .skip(start)
                    .take(5)
                    .map(|&i| {
                        let c = &menu.carts[i];
                        format!("[{}] {}", c.platform.dir_name(), c.stem)
                    })
                    .collect();
                return ("Select game to export".into(), rows, index - start);
            }
            Screen::Confirm(game) => (
                game.clone(),
                vec!["Cancel".into(), "Back up local progress and receive".into()],
            ),
            Screen::Done(status) => (title.into(), vec![status.clone()]),
        };
        (title, rows, index)
    }

    fn start_lan_pair(&mut self, host: bool) {
        let Some(root) = self.root().map(Path::to_owned) else {
            return;
        };
        self.settle_saves();
        let mut carts: Vec<_> = self.carts().cloned().collect();
        carts.sort_by(|a, b| {
            (slot_store::title_search::initial(&a.stem), &a.stem, &a.rom).cmp(&(
                slot_store::title_search::initial(&b.stem),
                &b.stem,
                &b.rom,
            ))
        });
        let outgoing = carts
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                let dir = root.join("Saves").join(c.platform.dir_name());
                !lan_saves::duplicate(&carts, c)
                    && ["sav", "srm"]
                        .iter()
                        .any(|ext| dir.join(format!("{}.{ext}", c.stem)).is_file())
            })
            .map(|(index, _)| index)
            .collect();
        self.lan_menu.carts = carts.clone();
        self.lan_menu.outgoing = outgoing;
        self.utility = Some((LAN, 0));
        match lan_saves::Job::start(root, carts, host, self.lan_menu.linkslot_peer) {
            Ok(job) => {
                self.lan_menu.job = Some(job);
                self.lan_menu.screen = Screen::Connecting;
            }
            Err(error) => self.lan_menu.screen = Screen::Done(error.to_string()),
        }
    }

    pub(super) fn poll_lan_saves(&mut self) {
        let Some(job) = &self.lan_menu.job else {
            return;
        };
        if !matches!(self.utility, Some((LAN, _))) || !matches!(self.phase, Phase::QuickMenu { .. })
        {
            self.lan_menu = LanMenu::default();
            return;
        }
        let event = match job.events.try_recv() {
            Ok(event) => event,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                Event::Done(Err(std::io::Error::other("Connection interrupted")))
            }
        };
        self.lan_menu.screen = match event {
            Event::Connected(ip) => Screen::Direction(ip),
            Event::Pick if self.lan_menu.outgoing.is_empty() => {
                self.lan_menu.job = None;
                Screen::Done("No local save available to export".into())
            }
            Event::Pick => Screen::Games,
            Event::Receive => Screen::Waiting("Waiting for peer to choose a game"),
            Event::Confirm(name) => Screen::Confirm(name),
            Event::Done(result) => {
                self.lan_menu.job = None;
                Screen::Done(
                    result
                        .map(str::to_owned)
                        .unwrap_or_else(|error| format!("Sync failed · {error}")),
                )
            }
        };
        self.utility = Some((LAN, 0));
    }

    pub(super) fn slot_sync_input(&mut self, kind: u8, index: usize, action: Action) {
        let back = matches!(action, Action::GbaDown(Btn::B) | Action::QuickMenu);
        if kind == SLOT_SYNC {
            if back {
                self.utility = Some((59, 2));
                return;
            }
            match action {
                Action::GbaDown(Btn::Up | Btn::Down) => self.utility = Some((SLOT_SYNC, 1 - index)),
                Action::GbaDown(Btn::A) if index == 0 => self.open_linksave(),
                Action::GbaDown(Btn::A) => self.open_lan(),
                _ => {}
            }
            return;
        }
        if back {
            self.lan_menu = LanMenu::default();
            self.close_transfer_radio();
            self.utility = Some((SLOT_SYNC, 1));
            return;
        }
        let count = match self.lan_menu.screen {
            Screen::Pair => 4,
            Screen::Direction(_) | Screen::Confirm(_) => 2,
            Screen::Games => self.lan_menu.outgoing.len(),
            _ => 1,
        };
        match action {
            Action::GbaDown(Btn::Up) => self.utility = Some((LAN, (index + count - 1) % count)),
            Action::GbaDown(Btn::Down) => self.utility = Some((LAN, (index + 1) % count)),
            Action::GbaDown(Btn::Left) if matches!(self.lan_menu.screen, Screen::Games) => {
                self.utility = Some((LAN, index.saturating_sub(5)))
            }
            Action::GbaDown(Btn::Right) if matches!(self.lan_menu.screen, Screen::Games) => {
                self.utility = Some((LAN, (index + 5).min(count - 1)))
            }
            Action::GbaDown(Btn::A) => {
                let input = match self.lan_menu.screen {
                    Screen::Pair if index < 2 => {
                        self.start_lan_pair(index == 0);
                        return;
                    }
                    Screen::Pair if index == 2 => {
                        self.lan_menu.linkslot_peer = !self.lan_menu.linkslot_peer;
                        return;
                    }
                    Screen::Pair => {
                        self.open_lan();
                        return;
                    }
                    Screen::Done(_) => {
                        self.open_lan_connected();
                        return;
                    }
                    Screen::Direction(_) => Input::Direction(index == 0),
                    Screen::Games => Input::Game(self.lan_menu.outgoing[index]),
                    Screen::Confirm(_) => Input::Confirm(index == 1),
                    _ => return,
                };
                if let Some(job) = &self.lan_menu.job {
                    job.send(input);
                    self.lan_menu.screen = Screen::Waiting("Syncing…");
                    self.utility = Some((LAN, 0));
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
    fn save_sync_menu_keeps_cloud_and_lan_as_separate_choices() {
        let mut app = App::new(Vec::new());
        let root = tempfile::tempdir().unwrap();
        app.root = Some(root.path().to_owned());
        app.phase = Phase::QuickMenu { row: QuickRow::PhoneTransfer };
        app.utility = Some((59, 2));
        app.phone_input(59, 2, Action::GbaDown(Btn::A));
        let (title, rows, _) = app.utility_text().unwrap();
        assert_eq!(title, "Sync with other Slot frontends");
        assert_eq!(rows, ["Cloud Sync", "LAN Sync"]);
        app.slot_sync_input(63, 0, Action::GbaDown(Btn::A));
        assert_eq!(app.utility, Some((62, 0)));
        app.linksave_input(62, 0, Action::GbaDown(Btn::B));
        assert_eq!(app.utility, Some((63, 0)));
        app.slot_sync_input(63, 1, Action::GbaDown(Btn::A));
        assert_eq!(app.utility, Some((64, 0)));
        app.slot_sync_input(64, 2, Action::GbaDown(Btn::A));
        assert!(app.utility_text().unwrap().1[2].ends_with("linkSlot"));
    }
}
