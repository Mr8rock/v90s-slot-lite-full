use super::*;
use crate::label_downloads::{self, Event, Job};

#[derive(Default)]
pub(super) struct LabelsMenu {
    job: Option<Job>,
    message: String,
}

impl App {
    pub(super) fn labels_running(&self) -> bool {self.labels_menu.job.is_some()}
    pub(super) fn open_labels(&mut self) {
        if self.labels_menu.job.is_none() {
            self.labels_menu.message.clear();
        }
        self.utility = Some((11, 0));
    }

    pub(super) fn labels_text(&self, index: usize) -> (String, Vec<String>, usize) {
        let mut rows = vec!["Download current cart label".into(), "Batch Fill Missing Labels".into(), "Connect Wi-Fi".into()];
        if !self.labels_menu.message.is_empty() { rows.push(self.labels_menu.message.clone()); }
        ("Cart Labels".into(), rows, index)
    }

    pub(super) fn labels_input(&mut self, index: usize, action: Action) {
        if let Some(job) = &self.labels_menu.job {
            if matches!(action, Action::GbaDown(Btn::B) | Action::QuickMenu) {
                job.cancel();
                self.labels_menu.message = "Stopping download…".into();
            }
            return;
        }
        match action {
            Action::GbaDown(Btn::B) | Action::QuickMenu => {if self.wifi.labels.is_some(){self.close_transfer_radio();} self.utility = None;},
            Action::GbaDown(Btn::Up) => self.utility = Some((11, (index + 2) % 3)),
            Action::GbaDown(Btn::Down) => self.utility = Some((11, (index + 1) % 3)),
            Action::GbaDown(Btn::A) | Action::Insert if index == 2 => {
                if self.link_active() {self.labels_menu.message="Exit Link Play first".into();return;}
                if self.wifi_connected(){self.wifi.labels=Some(2);self.show_wifi_settings();}
                else { self.wifi_start(); self.wifi.labels=Some(2); }
            },
            Action::GbaDown(Btn::A) | Action::Insert => {
                let Some(root) = self.root().map(Path::to_owned) else { return; };
                let carts = if index == 0 {
                    self.shelf().carts.get(self.shelf().index).cloned().into_iter().collect()
                } else {
                    let mut seen = std::collections::HashSet::new();
                    self.shelves.iter().flat_map(|(_, s)| &s.carts)
                        .filter(|c| seen.insert(c.rom.clone())).cloned().collect::<Vec<_>>()
                };
                let missing: Vec<_> = carts.into_iter().filter(|c| !c.label.as_ref().is_some_and(|p| p.is_file())).collect();
                if missing.is_empty() {
                    self.labels_menu.message = "No labels to download".into();
                    return;
                }
                #[cfg(feature="device")]
                if !self.wifi_connected() && !label_downloads::wired_route() {
                    if self.link_active(){self.labels_menu.message="Exit Link Play first".into();return;}
                    self.wifi_start();self.wifi.labels=Some(index);return;
                }
                self.labels_menu.message = "Connecting to art library…   B Stop".into();
                match label_downloads::start(root, missing) {
                    Ok(job) => self.labels_menu.job = Some(job),
                    Err(_) => self.labels_menu.message = "Cannot start download".into(),
                }
            }
            _ => {}
        }
    }

    pub(super) fn poll_labels(&mut self) {
        let Some(job) = &self.labels_menu.job else { return; };
        let mut done = false;
        loop {
            match job.events.try_recv() {
                Ok(Event::Status(s)) => self.labels_menu.message = s,
                Ok(Event::Finished(s)) => {
                    self.labels_menu.message = s;
                    done = true;
                    break;
                }
                Ok(Event::Installed(rom, label)) => {
                    for (_, shelf) in &mut self.shelves {
                        for i in 0..shelf.carts.len() {
                            if shelf.carts[i].rom == rom {
                                shelf.carts[i].label = Some(label.clone());
                                self.orphaned.extend(shelf.take_face(i));
                            }
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.labels_menu.message = "Download interrupted; please retry".into();
                    done = true;
                    break;
                }
            }
        }
        if done { self.labels_menu.job = None; if self.wifi.labels.is_some(){ self.close_transfer_radio(); } }
    }
}
