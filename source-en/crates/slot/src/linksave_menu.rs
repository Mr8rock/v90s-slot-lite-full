use super::*;
use sha2::{Digest, Sha256};
use slot_store::{atomic_write, progress_dir, StateRing};
use std::{fs, io, process::Command, sync::mpsc};

const CONFIG: &str = "linksave/Config/config.toml";
const LEGACY_CONFIG: &str = "linkSlot/Config/config.toml";
const PICKER: u8 = 61;
const SYNC: u8 = 62;

#[derive(Default)]
pub(super) struct LinkSaveMenu {
    carts: Vec<Cart>,
    selected: usize,
    worker: Option<mpsc::Receiver<Outcome>>,
    outcome: Option<Outcome>,
}

enum Outcome {
    Message(&'static str),
    Conflict(Option<u64>),
}

#[derive(Clone, Copy)]
enum Direction {
    Upload,
    Download,
}

fn config(root: &Path) -> Option<PathBuf> {
    [CONFIG, LEGACY_CONFIG]
        .into_iter()
        .map(|path| root.join(path))
        .find(|path| path.is_file())
}

fn marker(root: &Path, platform: Platform, stem: &str) -> PathBuf {
    progress_dir(
        root.join("linksave/Pending").join(platform.dir_name()),
        stem,
    )
    .join("battery")
}

pub(crate) fn record_import(root: &Path, platform: Platform, stem: &str, old: Option<&[u8]>) -> io::Result<()> {
    let pending = marker(root, platform, stem);
    fs::create_dir_all(pending.parent().unwrap())?;
    atomic_write(&pending, fingerprint(old).as_bytes())
}

fn fingerprint(save: Option<&[u8]>) -> String {
    save.map_or_else(
        || "missing".to_owned(),
        |data| format!("{:x}", Sha256::digest(data)),
    )
}

pub(crate) fn repair_import(root: &Path, platform: Platform, stem: &str) -> io::Result<()> {
    let pending = marker(root, platform, stem);
    let before = match fs::read_to_string(&pending) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let save = crate::persist::read_sav(root, platform, stem)?;
    if let Some(data) = save.filter(|data| before != fingerprint(Some(data))) {
        let cores = [Core::Mgba, Core::Gpsp, Core::Fceumm, Core::Snes9x];
        for core in cores.into_iter().filter(|core| core.runs(platform)) {
            StateRing::new(root, platform, core, stem).retire_resume("linksave")?;
            crate::save_backup::commit_platform_battery(root, platform, core, stem, &data)?;
        }
    }
    fs::remove_file(pending)
}

fn rom_digest(path: &Path) -> io::Result<String> {
    slot_store::rom::with_reader(path, |reader, _, _| {
        let mut hash = Sha256::new();
        let mut buf = [0; 32768];
        loop {
            let count = reader.read(&mut buf)?;
            if count == 0 {
                return Ok(format!("{:x}", hash.finalize()));
            }
            hash.update(&buf[..count]);
        }
    })
}

fn execute(
    root: &Path,
    cart: &Cart,
    resolution: Option<(Direction, Option<u64>)>,
) -> Result<Outcome, &'static str> {
    let config = config(root).ok_or("Configure LinkSave cloud first")?;
    let digest = rom_digest(&cart.rom).map_err(|_| "Failed to read ROM")?;
    #[cfg(feature = "device")]
    let runtime = tempfile::tempdir_in("/tmp").map_err(|_| "Cannot create LinkSave runtime dir")?;
    #[cfg(feature = "device")]
    let mut command = {
        use std::os::unix::{fs::PermissionsExt, process::CommandExt};
        let path = runtime.path().join("linksave");
        fs::copy(root.join("System/linksave"), &path).map_err(|_| "Copy System/linksave again")?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
            .map_err(|_| "Cannot start LinkSave")?;
        let mut command = Command::new(path);
        let parent = std::process::id();
        // Stop the helper if the frontend exits. The card marker survives either process.
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(io::Error::last_os_error());
                }
                if libc::getppid() as u32 != parent {
                    return Err(io::Error::from_raw_os_error(libc::ESRCH));
                }
                Ok(())
            });
        }
        command
    };
    #[cfg(not(feature = "device"))]
    let mut command = Command::new(root.join(if cfg!(windows) {
        "System/linksave.exe"
    } else {
        "System/linksave"
    }));

    crate::save_backup::probe(root).map_err(|_| "Memory card is not writable")?;
    repair_import(root, cart.platform, &cart.stem).map_err(|_| "Last sync needs recovery; check memory card")?;
    let previous = crate::persist::read_sav(root, cart.platform, &cart.stem)
        .map_err(|_| "Cannot read local save")?;
    // LinkSave expects .sav, while Slot also accepts an older .srm.
    let canonical = root
        .join("Saves")
        .join(cart.platform.dir_name())
        .join(format!("{}.sav", cart.stem));
    if let Some(data) = previous.as_ref().filter(|_| !canonical.exists()) {
        atomic_write(&canonical, data).map_err(|_| "Cannot migrate legacy .srm save")?;
    }
    let pending = marker(root, cart.platform, &cart.stem);
    fs::create_dir_all(pending.parent().unwrap()).map_err(|_| "Cannot create sync record")?;
    atomic_write(&pending, fingerprint(previous.as_deref()).as_bytes())
        .map_err(|_| "Cannot record sync status")?;

    let core = slot_store::core_for_platform(root, &cart.stem, cart.platform);
    command
        .arg("sync")
        .arg("--root")
        .arg(root)
        .arg("--profile")
        .arg("linkslot")
        .arg("--config")
        .arg(config)
        .arg("--platform")
        .arg(cart.platform.dir_name())
        .arg("--emulator")
        .arg(core.as_str())
        .arg("--game")
        .arg(&cart.stem)
        .arg("--rom-sha256")
        .arg(&digest)
        .args(["--only", "sav", "--log-file", "Logs/linksave.log"])
        .stdin(std::process::Stdio::null());
    if let Some((direction, version)) = resolution {
        command.args([
            "--resolve",
            match direction {
                Direction::Upload => "sav=upload",
                Direction::Download => "sav=download",
            },
        ]);
        if let Some(version) = version {
            command.arg("--expect").arg(format!("sav={version}"));
        }
    }
    let output = command.output();
    repair_import(root, cart.platform, &cart.stem)
        .map_err(|_| "Save sync records not tidy; check memory card")?;
    let output = output.map_err(|_| "Cannot start LinkSave")?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let field = |key: &str| {
        stdout
            .lines()
            .rev()
            .filter_map(|l| l.split_once('='))
            .find_map(|(k, value)| (k == key).then_some(value))
    };
    Ok(match field("LINKSLOT_RESULT") {
        Some("conflict") if resolution.is_none() => Outcome::Conflict(
            field("LINKSLOT_SAV_CLOUD_VERSION")
                .or_else(|| field("LINKSLOT_CLOUD_VERSION"))
                .and_then(|v| v.parse().ok()),
        ),
        Some("ok") if output.status.success() => {
            Outcome::Message(match field("LINKSLOT_DIRECTION") {
                Some("upload") => "Local save uploaded",
                Some("download") => "Cloud save downloaded; load it in-game",
                _ => "Sync complete",
            })
        }
        Some("noop") if output.status.success() => Outcome::Message("Nothing to sync, or neither side has a save"),
        _ => Outcome::Message(match field("LINKSLOT_ERROR") {
            Some("config") => "Check LinkSave cloud settings",
            Some("auth") => "Cloud login rejected; check your account",
            Some("clock" | "cert") => "Check handheld clock or cloud certificate",
            Some("changed-since" | "remote-rollback") => "Cloud version changed; sync again",
            Some("busy") => "Save sync in progress for this game",
            Some("net" | "timeout" | "server") => "Cannot reach cloud; check network and service",
            _ => "Sync failed; see Logs/linksave.log",
        }),
    })
}

impl App {
    pub(super) fn open_linksave(&mut self) {
        let Some(root) = self.root() else {
            return;
        };
        let configured = config(root).is_some();
        self.linksave = LinkSaveMenu::default();
        if !configured {
            self.linksave.outcome = Some(Outcome::Message("Configure linksave/Config/config.toml"));
            self.utility = Some((SYNC, 0));
            return;
        }
        self.linksave.carts = self.carts().cloned().collect();
        self.utility = Some((PICKER, 0));
    }

    pub(super) fn linksave_rows(&self, kind: u8, index: usize) -> (String, Vec<String>, usize) {
        let menu = &self.linksave;
        if kind == PICKER {
            let start = index / 5 * 5;
            let rows: Vec<_> = menu
                .carts
                .iter()
                .skip(start)
                .take(5)
                .map(|cart| format!("[{}] {}", cart.platform.dir_name(), cart.stem))
                .collect();
            return (
                "Cloud Sync · Select Game".into(),
                if rows.is_empty() {
                    vec!["No games".into()]
                } else {
                    rows
                },
                index - start,
            );
        }
        let title = menu
            .carts
            .get(menu.selected)
            .map_or("LinkSave", |c| c.stem.as_str())
            .to_owned();
        let rows = match &menu.outcome {
            Some(Outcome::Conflict(_)) => vec![
                "Cancel, keep both saves",
                "Keep local progress & upload",
                "Keep cloud progress & download",
            ],
            Some(Outcome::Message(message)) => vec![*message],
            None => vec!["Syncing in-game save…"],
        };
        (title, rows.into_iter().map(str::to_owned).collect(), index)
    }

    pub(super) fn poll_linksave(&mut self) {
        let Some(worker) = &self.linksave.worker else {
            return;
        };
        let outcome = match worker.try_recv() {
            Ok(outcome) => outcome,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Message("Sync interrupted; please retry"),
        };
        if !matches!(outcome, Outcome::Conflict(_)) {
            self.close_transfer_radio();
        }
        self.linksave.worker = None;
        self.linksave.outcome = Some(outcome);
        self.utility = Some((SYNC, 0));
    }

    pub(super) fn start_linksave(&mut self) {
        self.run_linksave(None);
    }

    fn run_linksave(&mut self, resolution: Option<(Direction, Option<u64>)>) {
        let Some(root) = self.root().map(Path::to_owned) else {
            return;
        };
        let Some(cart) = self.linksave.carts.get(self.linksave.selected).cloned() else {
            return;
        };
        self.settle_saves();
        let (tx, rx) = mpsc::channel();
        self.linksave.outcome = None;
        self.utility = Some((SYNC, 0));
        let spawn = std::thread::Builder::new()
            .name("slot-linksave".into())
            .spawn(move || {
                let result = execute(&root, &cart, resolution).unwrap_or_else(Outcome::Message);
                let _ = tx.send(result);
            });
        if spawn.is_ok() {
            self.linksave.worker = Some(rx);
        } else {
            self.close_transfer_radio();
            self.linksave.outcome = Some(Outcome::Message("Cannot start sync task"));
        }
    }

    pub(super) fn linksave_input(&mut self, kind: u8, index: usize, action: Action) {
        if self.linksave.worker.is_some() {
            return;
        }
        let back = matches!(action, Action::GbaDown(Btn::B) | Action::QuickMenu);
        if kind == PICKER {
            if back {
                self.utility = Some((63, 0));
                return;
            }
            let count = self.linksave.carts.len();
            if count == 0 {
                return;
            }
            match action {
                Action::GbaDown(Btn::Up) => {
                    self.utility = Some((PICKER, (index + count - 1) % count))
                }
                Action::GbaDown(Btn::Down) => self.utility = Some((PICKER, (index + 1) % count)),
                Action::GbaDown(Btn::Left) => {
                    self.utility = Some((PICKER, index.saturating_sub(5)))
                }
                Action::GbaDown(Btn::Right) => {
                    self.utility = Some((PICKER, (index + 5).min(count - 1)))
                }
                Action::GbaDown(Btn::A) => {
                    self.linksave.selected = index;
                    let selected = &self.linksave.carts[index];
                    if self
                        .linksave
                        .carts
                        .iter()
                        .filter(|c| {
                            c.platform == selected.platform
                                && c.stem.eq_ignore_ascii_case(&selected.stem)
                        })
                        .count()
                        != 1
                    {
                        self.linksave.outcome =
                            Some(Outcome::Message("Duplicate ROM names; distinguish local game names first"));
                        self.utility = Some((SYNC, 0));
                        return;
                    }
                    #[cfg(feature = "device")]
                    {
                        self.wifi_start();
                        self.wifi.linksave = true;
                    }
                    #[cfg(not(feature = "device"))]
                    self.start_linksave();
                }
                _ => {}
            }
            return;
        }
        if let Some(Outcome::Conflict(version)) = self.linksave.outcome {
            match action {
                Action::GbaDown(Btn::Up) => self.utility = Some((SYNC, (index + 2) % 3)),
                Action::GbaDown(Btn::Down) => self.utility = Some((SYNC, (index + 1) % 3)),
                Action::GbaDown(Btn::A) if index > 0 => {
                    let direction = if index == 1 {
                        Direction::Upload
                    } else {
                        Direction::Download
                    };
                    self.run_linksave(Some((direction, version)));
                }
                Action::GbaDown(Btn::A) | Action::GbaDown(Btn::B) | Action::QuickMenu => {
                    self.finish_linksave()
                }
                _ => {}
            }
        } else if back || action == Action::GbaDown(Btn::A) {
            self.finish_linksave();
        }
    }

    pub(super) fn finish_linksave(&mut self) {
        self.close_transfer_radio();
        self.utility = Some(if self.linksave.carts.is_empty() {
            (63, 0)
        } else {
            (PICKER, self.linksave.selected)
        });
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the official Windows binary and a temporary LinkSave HTTP server"]
    fn linksave_conflict_download_preserves_old_resume_in_archive() {
        let tmp = tempfile::tempdir().unwrap();
        let helper = std::env::var_os("SLOT_LINKSAVE_TEST_EXE").unwrap();
        let url = std::env::var("SLOT_LINKSAVE_TEST_URL").unwrap();
        let make = |card: &str, name: &str| {
            let root = tmp.path().join(card);
            for dir in ["System", "Config", "Games/GBA", "Saves/GBA", "linksave/Config"] {
                fs::create_dir_all(root.join(dir)).unwrap();
            }
            fs::copy(&helper, root.join("System/linksave.exe")).unwrap();
            let conf = format!(
                "active = \"default\"\n[[storage]]\nid = \"default\"\nname = \"Local test\"\nkind = \"http\"\nurl = \"{url}\"\napp = \"linkSlot\"\nremote_root = \"/linkSlot\"\n[device]\nid = \"{card}\"\n"
            );
            fs::write(root.join(CONFIG), conf).unwrap();
            fs::write(root.join("Games/GBA").join(format!("{name}.gba")), b"LinkSave R28 test ROM").unwrap();
            let cart = slot_store::scan(&root).unwrap().remove(0);
            (root, cart)
        };
        let (local, cart) = make("lite-r28", "Test");
        let (peer, other) = make("peer-r28", "Same ROM");
        let write = |root: &Path, cart: &Cart, value| {
            fs::write(root.join("Saves/GBA").join(format!("{}.sav", cart.stem)), vec![value; 32768]).unwrap();
        };
        write(&local, &cart, 1u8);
        assert!(matches!(execute(&local, &cart, None).unwrap(), Outcome::Message("Local save uploaded")));
        assert!(matches!(execute(&peer, &other, None).unwrap(), Outcome::Message("Cloud save downloaded; load it in-game")));
        write(&peer, &other, 3u8);
        write(&local, &cart, 2u8);
        let ring = StateRing::new(&local, Platform::Gba, Core::Mgba, &cart.stem);
        ring.write_resume(b"older resume").unwrap();
        assert!(matches!(execute(&peer, &other, None).unwrap(), Outcome::Message("Local save uploaded")));
        let Outcome::Conflict(Some(version)) = execute(&local, &cart, None).unwrap() else { panic!("expected versioned conflict") };
        assert_eq!(crate::persist::read_sav(&local, Platform::Gba, &cart.stem).unwrap(), Some(vec![2; 32768]));
        assert_eq!(ring.read_resume().unwrap(), Some(b"older resume".to_vec()));
        assert!(matches!(execute(&local, &cart, Some((Direction::Download, Some(version)))).unwrap(),
            Outcome::Message("Cloud save downloaded; load it in-game")));
        assert_eq!(crate::persist::read_sav(&local, Platform::Gba, &cart.stem).unwrap(), Some(vec![3; 32768]));
        assert!(ring.read_resume().unwrap().is_none());
        assert!(!marker(&local, Platform::Gba, &cart.stem).exists());
    }
}
