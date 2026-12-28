use super::*;
use std::net::Ipv4Addr;

pub(super) const DESKTOP_ADDRESS: u8 = 65;

impl App {
    fn phone_cart(&self) -> Result<&Cart, &'static str> {
        if !matches!(self.phase, Phase::QuickMenu { .. }) || self.link_active() {
            return Err("Exit game and Link Play first");
        }
        let cart = self
            .shelf()
            .carts
            .get(self.shelf().index)
            .ok_or("Select a GBA game on the shelf first")?;
        if cart.platform != Platform::Gba {
            return Err("This feature supports GBA carts only");
        }
        let key = cart.stem.to_lowercase();
        if self.carts().any(|other| {
            other.platform == cart.platform
                && other.rom != cart.rom
                && other.stem.to_lowercase() == key
        }) {
            return Err("Duplicate GBA cart names; distinguish game names first");
        }
        if self.root().is_none() {
            return Err("No memory card found");
        }
        Ok(cart)
    }

    pub(super) fn open_pegasus(&mut self, address: Option<Ipv4Addr>) {
        self.settle_saves();
        let carts=self.carts().filter(|c|!c.platform.tv()).cloned().collect();
        let Some(root)=self.root() else {self.save_notice=Some("No memory card found".into());self.utility=Some((53,0));return};
        match crate::pegasus::Host::new(root,carts,address){
            Ok(host)=>{self.pegasus=Some(host);self.utility=Some((60,0));},
            Err(e)=>{self.save_notice=Some(format!("Cannot monitor Wi-Fi: {e}"));self.utility=Some((53,0));}
        }
    }

    pub(super) fn open_phone(&mut self) {
        self.save_notice = if self.root().is_none() {
            Some("No memory card found".into())
        } else if self.link_active() {
            Some("Exit game link first".into())
        } else if self.labels_running() {
            Some("Downloading cart labels; connect Wi-Fi later".into())
        } else {
            None
        };
        if self.save_notice.is_some() {
            self.utility = Some((53, 0));
        } else {
            #[cfg(windows)]
            self.choose_desktop_address();
            #[cfg(not(windows))]
            self.wifi_start();
        }
    }

    #[cfg(windows)]
    fn choose_desktop_address(&mut self) {
        self.desktop_transfer_addresses.clear();
        match crate::desktop_network::transfer_addresses() {
            Ok(addresses) if !addresses.is_empty() => {
                self.desktop_transfer_addresses = addresses;
                self.utility = Some((DESKTOP_ADDRESS, 0));
            }
            Ok(_) => {
                self.save_notice = Some("Connect to LAN first, or enable Windows Mobile Hotspot".into());
                self.utility = Some((53, 0));
            }
            Err(error) => {
                self.save_notice = Some(format!("Cannot read PC LAN address: {error}"));
                self.utility = Some((53, 0));
            }
        }
    }

    fn museum_menu_back(&self) -> (u8, usize) {
        #[cfg(windows)]
        if !self.desktop_transfer_addresses.is_empty() {
            return (DESKTOP_ADDRESS, 0);
        }
        (50, 0)
    }

    pub(super) fn open_museum_grid(&mut self, address: Option<Ipv4Addr>) {
        self.settle_saves();
        let carts = self
            .carts()
            .filter(|c| c.platform == Platform::Gba)
            .cloned()
            .collect();
        let job = self
            .root()
            .ok_or_else(|| "No memory card found".to_owned())
            .and_then(|root| {
                crate::museum_job::Job::start(root, carts, address).map_err(|e| format!("Cannot start transfer: {e}"))
            });
        match job {
            Ok(job) => {
                self.museum = Some(job);
                self.utility = Some((55, 0));
            }
            Err(why) => {
                self.save_notice = Some(why);
                self.utility = Some((53, 0));
            }
        }
    }
    pub(crate) fn museum_grid(&self) -> Option<&crate::museum_job::Job> {
        if self.utility.map(|v| v.0) != Some(55) || !matches!(self.phase, Phase::QuickMenu { .. }) {
            return None;
        }
        self.museum
            .as_ref()
            .filter(|j| j.screen == crate::museum_job::Screen::Games)
    }
    pub(super) fn phone_rows(&self, kind: u8, index: usize) -> (String, Vec<String>, usize) {
        #[cfg(windows)]
        if kind == DESKTOP_ADDRESS {
            let start = index / 5 * 5;
            let rows = self.desktop_transfer_addresses.iter().skip(start).take(5)
                .map(ToString::to_string).collect();
            return ("Select PC IP on same subnet as Android device".into(), rows, index - start);
        }
        if kind==59 {return ("Save Sync".into(),vec!["Transfer saves with AYASpace".into(),"Transfer saves with SkyGarden (Android)".into(),"Sync with other Slot frontends".into()],index)}
        if kind==60 {
            let Some(h)=&self.pegasus else{return Default::default()};
            let title=format!("{} · {}",h.address,h.status);
            if h.picking {
                let first=index/5*5;
                let rows=h.outgoing.iter().skip(first).take(5).map(|&i|format!("[{}] {}",h.carts[i].platform.dir_name(),h.carts[i].stem)).collect();
                return ("Select game to send".into(),rows,index-first)
            }
            let rows=if h.ready(){vec!["Slot → SkyGarden".into(),"SkyGarden → Slot".into()]}else{vec![if h.done{"A Back".into()}else{"Keep both devices on the same Wi-Fi".into()}]};
            return (title,rows,index)
        }
        if kind == 53 {
            return (
                if self.pegasus_target {"Transfer saves with SkyGarden (Android)"} else {"Transfer saves with AYASpace"}.into(),
                vec![self.save_notice.clone().unwrap_or_default()],
                0,
            );
        }
        if kind == 55 {
            return self
                .museum
                .as_ref()
                .map(|j| j.display())
                .unwrap_or_default();
        }
        let (title, rows) = match kind {
            51 => ("Export will replace the transfer file", vec!["Cancel", "Back up old file and export"]),
            52 => ("Load the save in-game after importing", vec!["Cancel", "Back up existing progress and import"]),
            54 => (
                "Memory Card File Transfer",
                vec!["Export handheld save", "Import phone save"],
            ),
            _ => (
                "Transfer saves with AYASpace",
                vec!["Select paired games", "Connect Wi-Fi / Change Network", "Memory Card File Transfer"],
            ),
        };
        (
            if kind == 50 {
                format!("Save Transfer · Wi-Fi: {}", self.wifi.name())
            } else {
                format!("{title} · {}", self.selected_stem().unwrap_or(""))
            },
            rows.into_iter().map(str::to_owned).collect(),
            index,
        )
    }

    pub(super) fn poll_museum(&mut self) {
        if let Some(h)=self.pegasus.as_mut(){if matches!(self.utility,Some((60,_))){h.poll()}else{self.pegasus=None;}}
        if self.museum.is_none() {
            return;
        }
        if !matches!(self.utility, Some((55, _))) || !matches!(self.phase, Phase::QuickMenu { .. })
        {
            self.museum = None;
            return;
        }
        if let Err(e) = self.museum.as_mut().unwrap().poll() {
            self.museum = None;
            self.save_notice = Some(e.to_string());
            self.utility = Some((53, 0));
        }
    }

    pub(super) fn phone_input(&mut self, kind: u8, index: usize, action: Action) {
        #[cfg(windows)]
        if kind == DESKTOP_ADDRESS {
            let count = self.desktop_transfer_addresses.len();
            match action {
                Action::GbaDown(Btn::B) | Action::QuickMenu => {
                    self.desktop_transfer_addresses.clear();
                    self.utility = Some((59, usize::from(self.pegasus_target)));
                }
                Action::GbaDown(Btn::Up) if count > 0 => {
                    self.utility = Some((kind, (index + count - 1) % count));
                }
                Action::GbaDown(Btn::Down) if count > 0 => {
                    self.utility = Some((kind, (index + 1) % count));
                }
                Action::GbaDown(Btn::A) => {
                    if let Some(&address) = self.desktop_transfer_addresses.get(index) {
                        if self.pegasus_target {
                            self.open_pegasus(Some(address));
                        } else {
                            self.open_museum_grid(Some(address));
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if kind==59 {
            match action {
                Action::GbaDown(Btn::Up)=>self.utility=Some((59,(index+2)%3)),
                Action::GbaDown(Btn::Down)=>self.utility=Some((59,(index+1)%3)),
                Action::GbaDown(Btn::A) if index==2=>self.open_slot_sync(),
                Action::GbaDown(Btn::B)|Action::QuickMenu=>self.utility=None,
                Action::GbaDown(Btn::A)=>{self.pegasus_target=index==1;self.open_phone();},_=>{}
            }return
        }
        if kind==60 {
            let Some(root)=self.root().map(Path::to_owned) else {self.close_transfer_radio();self.utility=Some((59,1));return};
            let Some(h)=self.pegasus.as_mut() else{return};
            let n=if h.picking{h.outgoing.len()}else{2};
            match action {
                Action::GbaDown(Btn::B)|Action::QuickMenu if h.picking=>{h.picking=false;self.utility=Some((60,0));},
                Action::GbaDown(Btn::B)|Action::QuickMenu=>{self.close_transfer_radio();self.utility=Some((59,1));},
                Action::GbaDown(Btn::A) if h.done=>{self.close_transfer_radio();self.utility=Some((59,1));},
                Action::GbaDown(b @ (Btn::Up|Btn::Down|Btn::Left|Btn::Right)) if h.ready() && n>0=>{
                    let step=if matches!(b,Btn::Left|Btn::Right){5}else{1};
                    self.utility=Some((60,if matches!(b,Btn::Up|Btn::Left){(index+n-step%n)%n}else{(index+step)%n}));
                }
                Action::GbaDown(Btn::A) if h.ready()=>{
                    if !h.picking && index==0 {
                        if h.outgoing.is_empty(){h.status="No in-game save in Slot yet".into()}else{h.picking=true}
                    } else {
                        let game=if h.picking{h.outgoing.get(index).copied()}else{None};
                        if let Err(e)=h.start(&root,game){h.status=e.to_string()}
                        self.utility=Some((60,0));
                    }
                } _=>{}
            }return
        }
        if kind == 55 {
            if let Some(j) = self.museum.as_mut() {
                match action {
                    Action::GbaDown(Btn::Up) => {
                        j.move_focus(0, -1);
                        return;
                    }
                    Action::GbaDown(Btn::Down) => {
                        j.move_focus(0, 1);
                        return;
                    }
                    Action::GbaDown(Btn::Left) => {
                        j.move_focus(-1, 0);
                        return;
                    }
                    Action::GbaDown(Btn::Right) => {
                        j.move_focus(1, 0);
                        return;
                    }
                    Action::GbaDown(b @ (Btn::L1 | Btn::R1)) => {
                        j.letter(b == Btn::R1);
                        return;
                    }
                    Action::GbaDown(Btn::Start) => {
                        if let Err(e) = j.next() {
                            self.save_notice = Some(e.to_string());
                            self.museum = None;
                            self.utility = Some((53, 0));
                        }
                        return;
                    }
                    Action::GbaDown(Btn::B) if j.back_to_games() => return,
                    _ => {}
                }
            }
        }
        match action {
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.museum = None;
                self.utility = if matches!(kind, 51 | 52) {
                    Some((54, 0))
                } else if kind == 55 {
                    Some(self.museum_menu_back())
                } else if kind == 54 {
                    Some((50, 0))
                } else {
                    Some((59,usize::from(self.pegasus_target)))
                };
            }
            Action::GbaDown(direction @ (Btn::Up | Btn::Down)) if !matches!(kind, 53 | 55) => {
                let count = if kind == 50 { 3 } else { 2 };
                self.utility = Some((
                    kind,
                    (index + if direction == Btn::Down { 1 } else { count - 1 }) % count,
                ));
            }
            Action::GbaDown(Btn::A) => match (kind, index) {
                (53, _) => self.utility = Some((59,usize::from(self.pegasus_target))),
                (50, 2) => self.utility = Some((54, 0)),
                (50, 1) => self.show_wifi_settings(),
                (50, _) if !self.wifi_connected() => self.show_wifi_settings(),
                (50, _) => {
                    self.open_museum_grid(None);
                }
                (54, i) => self.utility = Some((51 + i as u8, 0)),
                (55, _) => {
                    if let Some(job) = self.museum.as_mut() {
                        if job.finished {
                            self.museum = None;
                            self.utility = Some(self.museum_menu_back());
                        } else if let Err(e) = job.approve() {
                            self.museum = None;
                            self.save_notice = Some(e.to_string());
                            self.utility = Some((53, 0));
                        }
                    }
                }
                (_, 0) => self.utility = Some((54, 0)),
                _ => {
                    self.settle_saves();
                    let result = self.phone_cart().map_err(str::to_owned).and_then(|cart| {
                        crate::phone_transfer::run(
                            self.root().unwrap(),
                            &cart.stem,
                            &cart.rom,
                            kind == 52,
                        )
                        .map_err(|e| {
                            eprintln!("slot: phone save transfer: {e}");
                            match e.kind() {
                                std::io::ErrorKind::NotFound if kind == 52 => {
                                    "No paired save or memory card found".into()
                                }
                                std::io::ErrorKind::NotFound => "No in-game save or memory card found".into(),
                                std::io::ErrorKind::InvalidData => e.to_string(),
                                _ => "Read/write failed; check memory card and retry".into(),
                            }
                        })
                    });
                    if result.is_ok() {
                        self.card_writes.ok("Import Saves from Phone");
                    }
                    self.save_notice = Some(result.map(str::to_owned).unwrap_or_else(|e| e));
                    self.utility = Some((53, 0));
                }
            },
            _ => {}
        }
    }
}

