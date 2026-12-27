use super::*;
use slot_store::collections::{self, Collection};

const HOME: u8 = 40;
const EDIT: u8 = 41;
const PICK: u8 = 42;
const ORDER: u8 = 43;
const NAME: u8 = 44;
pub(super) const FONT: u8 = 45;

#[derive(Default)]
pub(super) struct LibraryEditor {
    groups: Vec<Collection>,
    active: usize,
    games: Vec<Recent>,
    picked: Vec<bool>,
    draft: String,
    rounded: bool,
    generation: u64,
    letters: Vec<char>,
    pub(super) notice: Option<String>,
    pub(super) shelf_name: String,
}

impl App {
    pub fn library_stamp(&self) -> Option<(u8, usize, u64)> {
        self.utility
            .filter(|(kind, _)| (HOME..=FONT).contains(kind))
            .filter(|_| !self.shutting_down() && !self.repair_prompt())
            .map(|(kind, at)| (kind, at, self.library.generation))
    }
    pub(super) fn open_font(&mut self) {
        self.library.generation = self.library.generation.wrapping_add(1);
        self.library.notice = None;
        self.library.rounded = self.root().is_some_and(slot_ui::text::rounded_config);
        self.utility = Some((FONT, usize::from(self.library.rounded)));
    }

    pub(super) fn restore_collection(&mut self) {
        let Some(name) = self
            .state
            .shelf
            .as_deref()
            .and_then(|s| s.strip_prefix("collection/"))
            .map(str::to_owned)
        else {
            return;
        };
        self.open_collections();
        if let Some(i) = self.library.groups.iter().position(|g| g.name == name) {
            self.library.active = i;
            self.show_group();
        }
        self.utility = None;
    }

    pub(super) fn open_collections(&mut self) {
        let Some(root) = self.root() else { return };
        let groups = collections::read_collections(root);
        self.library.generation = self.library.generation.wrapping_add(1);
        self.library.groups = groups;
        self.library.games = self
            .carts()
            .map(|c| Recent {
                platform: c.platform,
                stem: c.stem.clone(),
            })
            .collect();
        self.library.notice = None;
        self.utility = Some((HOME, 0));
    }

    fn save_group(&mut self, group: Collection, create: bool) -> bool {
        let Some(root) = self.root() else {
            return false;
        };
        if let Err(e) = collections::write_collection(root, &group) {
            self.library.notice = Some(format!("Failed to write collection · {e}"));
            return false;
        }
        if create {
            self.library.active = self.library.groups.len();
            self.library.groups.push(group);
        } else {
            let refresh = self.shelves[self.shelf_at].0 == Rack::Collection
                && self.library.shelf_name == group.name;
            self.library.groups[self.library.active] = group;
            if refresh {
                let games = self.library.groups[self.library.active].games.clone();
                let carts: Vec<_> = games
                    .iter()
                    .filter_map(|g| {
                        self.carts()
                            .find(|c| c.platform == g.platform && c.stem == g.stem)
                            .cloned()
                    })
                    .collect();
                self.restock(self.shelf_at, carts);
            }
        }
        true
    }

    fn show_group(&mut self) {
        let group = &self.library.groups[self.library.active];
        let by_key: std::collections::HashMap<_, _> = self
            .carts()
            .map(|c| ((c.platform as u8, c.stem.as_str()), c))
            .collect();
        let carts: Vec<_> = group
            .games
            .iter()
            .filter_map(|g| {
                by_key
                    .get(&(g.platform as u8, g.stem.as_str()))
                    .map(|c| (*c).clone())
            })
            .collect();
        if carts.is_empty() {
            self.library.notice = Some("No playable games in this collection yet".into());
            return;
        }
        self.library.shelf_name = group.name.clone();
        let at = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Collection)
            .unwrap_or_else(|| {
                self.shelves.push((Rack::Collection, Shelf::new(vec![])));
                self.shelves.len() - 1
            });
        self.restock(at, carts);
        self.select_shelf(at);
        self.shelf_mut().select(0);
        self.phase = Phase::Shelf;
        self.utility = None;
        self.name_pending = true;
        self.mark_stars();
    }

    pub(super) fn library_rows(&self, kind: u8, index: usize) -> (String, Vec<String>, usize) {
        let lib = &self.library;
        let group = lib.groups.get(lib.active);
        let (title, rows) = match kind {
            HOME => (
                "Collections".into(),
                std::iter::once("+ New Collection".into())
                    .chain(
                        lib.groups
                            .iter()
                            .map(|c| format!("{}（{}）", c.name, c.games.len())),
                    )
                    .collect(),
            ),
            EDIT => (
                group.map_or("Collections", |g| &g.name).into(),
                ["Browse Carts", "Batch Add Games", "Reorder or remove games"]
                    .map(String::from)
                    .to_vec(),
            ),
            PICK => (
                "Batch Add Games".into(),
                std::iter::once(format!(
                    "Save Selection ({})",
                    lib.picked.iter().filter(|b| **b).count()
                ))
                .chain(lib.games.iter().zip(&lib.picked).map(|(g, b)| {
                    format!(
                        "{}  [{}] {}",
                        if *b { "●" } else { "○" },
                        g.platform.dir_name(),
                        g.stem
                    )
                }))
                .collect(),
            ),
            ORDER => (
                "Reorder or remove games".into(),
                group
                    .into_iter()
                    .flat_map(|c| &c.games)
                    .map(|g| format!("[{}] {}", g.platform.dir_name(), g.stem))
                    .chain(std::iter::once("Back to Collection".into()))
                    .collect(),
            ),
            NAME => (
                format!("Collection Name · {}", lib.draft),
                ["Done", "Backspace", "Clear"]
                    .map(String::from)
                    .into_iter()
                    .chain(lib.letters.iter().map(ToString::to_string))
                    .collect(),
            ),
            FONT => {
                let rounded = lib.rounded;
                (
                    "Interface Font".into(),
                    vec![
                        format!("{} Pixel Style", if rounded { "" } else { "● " }),
                        format!("{} Rounded Font", if rounded { "● " } else { "" }),
                        if cfg!(feature = "host") {
                            "Disable frontend (applies on restart)"
                        } else {
                            "Restart Now & Apply"
                        }
                        .into(),
                    ],
                )
            }
            _ => unreachable!(),
        };
        (title, rows, index)
    }

    pub(super) fn library_footer(&self, kind: u8) -> String {
        if let Some(msg) = &self.library.notice {
            return msg.clone();
        }
        match kind {
            HOME => "A Open  X Move Up  Y Move Down  B Back",
            ORDER => "Up/Down Select  L/R Move  X Remove  B Back",
            NAME => "Up/Down Pick  L/R Page  A Enter  B Back",
            PICK => "A Select  L/R Page  Top row Save  B Cancel",
            FONT => "A Select (applies on next launch)  B Back",
            _ => "Up/Down Select  A Open  B Back",
        }
        .into()
    }

    pub(super) fn library_input(&mut self, kind: u8, index: usize, action: Action) {
        if matches!(action, Action::GbaDown(_) | Action::QuickMenu) {
            self.library.generation = self.library.generation.wrapping_add(1);
        }
        if matches!(action, Action::GbaDown(Btn::B) | Action::QuickMenu) {
            self.library.notice = None;
            self.utility = match kind {
                EDIT => Some((HOME, self.library.active + 1)),
                PICK => Some((EDIT, 1)),
                ORDER => Some((EDIT, 2)),
                NAME => Some((HOME, 0)),
                _ => None,
            };
            return;
        }
        let Action::GbaDown(btn) = action else { return };
        self.library.notice = None;
        let count = match kind {
            HOME => 1 + self.library.groups.len(),
            EDIT | FONT => 3,
            PICK => 1 + self.library.games.len(),
            ORDER => 1 + self.library.groups[self.library.active].games.len(),
            NAME => 3 + self.library.letters.len(),
            _ => return,
        };
        if kind == HOME && index > 0 && matches!(btn, Btn::X | Btn::Y) {
            let from = index - 1;
            let to = if btn == Btn::X {
                from.checked_sub(1)
            } else {
                Some(from + 1)
            };
            let Some(to) = to.filter(|to| *to < self.library.groups.len()) else {
                return;
            };
            let mut order: Vec<_> = self.library.groups.iter().map(|g| g.name.clone()).collect();
            order.swap(from, to);
            let Some(root) = self.root() else { return };
            match collections::write_order(root, &order) {
                Ok(()) => {
                    self.library.groups.swap(from, to);
                    self.utility = Some((HOME, to + 1));
                }
                Err(e) => self.library.notice = Some(format!("Failed to save collection order · {e}")),
            }
            return;
        }
        if kind == ORDER && index < count - 1 && matches!(btn, Btn::Left | Btn::Right | Btn::X) {
            let mut group = self.library.groups[self.library.active].clone();
            let to = if btn == Btn::X {
                group.games.remove(index);
                index.min(group.games.len())
            } else if let Some(to) = group.swap(index, if btn == Btn::Right { 1 } else { -1 }) {
                to
            } else {
                return;
            };
            if self.save_group(group, false) {
                self.utility = Some((ORDER, to));
            }
            return;
        }
        if btn != Btn::A {
            let to = match btn {
                Btn::Down => (index + 1) % count,
                Btn::Up => (index + count - 1) % count,
                Btn::Left => index.saturating_sub(6),
                Btn::Right => (index + 6).min(count - 1),
                _ => return,
            };
            self.utility = Some((kind, to));
            return;
        }
        match kind {
            HOME if index == 0 => {
                let title = self.selected_stem().unwrap_or("").to_string();
                let mut n = self.library.groups.len() + 1;
                loop {
                    self.library.draft = format!("Collection {n}");
                    if collections::name_ok(&self.library.draft, &self.library.groups) {
                        break;
                    }
                    n += 1;
                }
                self.library.letters.clear();
                for c in title.chars().chain("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -".chars()) {
                    if !c.is_control() && !"/\\:*?\"<>|.".contains(c) && !self.library.letters.contains(&c){ self.library.letters.push(c); }
                }
                self.utility = Some((NAME, 0));
            }
            HOME => {
                self.library.active = index - 1;
                self.utility = Some((EDIT, 0));
            }
            NAME if index == 0 => {
                let name = self.library.draft.trim().to_string();
                if !collections::name_ok(&name, &self.library.groups) {
                    self.library.notice = Some("Name invalid or already in use".into());
                    return;
                }
                if self.save_group(
                    Collection {
                        name,
                        games: vec![],
                    },
                    true,
                ) {
                    self.utility = Some((EDIT, 1));
                }
            }
            NAME => match index {
                1 => {
                    self.library.draft.pop();
                }
                2 => self.library.draft.clear(),
                i if self.library.draft.len() < 180 => {
                    self.library.draft.push(self.library.letters[i - 3])
                }
                _ => (),
            },
            EDIT if index == 0 => self.show_group(),
            EDIT if index == 1 => {
                self.library.picked = vec![false; self.library.games.len()];
                self.utility = Some((PICK, 0));
            }
            EDIT => self.utility = Some((ORDER, 0)),
            PICK if index == 0 => {
                let mut group = self.library.groups[self.library.active].clone();
                let additions: Vec<_> = self
                    .library
                    .games
                    .iter()
                    .zip(&self.library.picked)
                    .filter(|(_, b)| **b)
                    .map(|(g, _)| g.clone())
                    .collect();
                let added = group.add(&additions);
                if self.save_group(group, false) {
                    self.utility = Some((EDIT, 0));
                    self.library.notice = Some(format!("Added {added} games"));
                }
            }
            PICK => self.library.picked[index - 1] = !self.library.picked[index - 1],
            ORDER if index == count - 1 => self.utility = Some((EDIT, 2)),
            FONT if index < 2 => {
                if let Some(root) = self.root() {
                    let result = slot_store::atomic_write(
                        &root.join("Config/ui-font.txt"),
                        if index == 1 { b"rounded\n" } else { b"pixel\n" },
                    );
                    if result.is_ok() {
                        self.library.rounded = index == 1;
                    }
                    self.library.notice = Some(match result {
                        Ok(()) => "Selection saved; restart now or applies next launch".into(),
                        Err(e) => format!("Save failed · {e}"),
                    });
                }
            }
            FONT => {
                self.utility = None;
                self.begin_restart();
            }
            _ => (),
        }
    }
}
