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
    let config = config(root).ok_or("请先配置 LinkSave 云端")?;
    let digest = rom_digest(&cart.rom).map_err(|_| "读取 ROM 失败")?;
    #[cfg(feature = "device")]
    let runtime = tempfile::tempdir_in("/tmp").map_err(|_| "无法创建 LinkSave 运行目录")?;
    #[cfg(feature = "device")]
    let mut command = {
        use std::os::unix::{fs::PermissionsExt, process::CommandExt};
        let path = runtime.path().join("linksave");
        fs::copy(root.join("System/linksave"), &path).map_err(|_| "请重新复制 System/linksave")?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
            .map_err(|_| "无法启动 LinkSave")?;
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

    crate::save_backup::probe(root).map_err(|_| "存储卡无法写入")?;
    repair_import(root, cart.platform, &cart.stem).map_err(|_| "上次同步需要恢复，请检查存储卡")?;
    let previous = crate::persist::read_sav(root, cart.platform, &cart.stem)
        .map_err(|_| "无法读取本机存档")?;
    // LinkSave expects .sav, while Slot also accepts an older .srm.
    let canonical = root
        .join("Saves")
        .join(cart.platform.dir_name())
        .join(format!("{}.sav", cart.stem));
    if let Some(data) = previous.as_ref().filter(|_| !canonical.exists()) {
        atomic_write(&canonical, data).map_err(|_| "无法迁移旧 .srm 存档")?;
    }
    let pending = marker(root, cart.platform, &cart.stem);
    fs::create_dir_all(pending.parent().unwrap()).map_err(|_| "无法创建同步记录")?;
    atomic_write(&pending, fingerprint(previous.as_deref()).as_bytes())
        .map_err(|_| "无法记录同步状态")?;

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
        .map_err(|_| "存档同步记录尚未整理，请检查存储卡")?;
    let output = output.map_err(|_| "无法启动 LinkSave")?;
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
                Some("upload") => "已上传本机存档",
                Some("download") => "已下载云端存档，请在游戏内读档",
                _ => "同步完成",
            })
        }
        Some("noop") if output.status.success() => Outcome::Message("无需同步，或两端尚无存档"),
        _ => Outcome::Message(match field("LINKSLOT_ERROR") {
            Some("config") => "请检查 LinkSave 云端配置",
            Some("auth") => "云端拒绝登录，请检查账号",
            Some("clock" | "cert") => "请检查掌机时钟或云端证书",
            Some("changed-since" | "remote-rollback") => "云端版本已变化，请重新同步",
            Some("busy") => "此游戏的存档同步正在进行",
            Some("net" | "timeout" | "server") => "无法连接云端，请检查网络和服务",
            _ => "同步失败，详见 Logs/linksave.log",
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
            self.linksave.outcome = Some(Outcome::Message("请配置 linksave/Config/config.toml"));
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
                "云端同步 · 选择游戏".into(),
                if rows.is_empty() {
                    vec!["暂无游戏".into()]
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
                "取消，保留两份进度",
                "保留本机进度并上传",
                "保留云端进度并下载",
            ],
            Some(Outcome::Message(message)) => vec![*message],
            None => vec!["正在同步游戏内存档…"],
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
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Message("同步中断，请重试"),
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
            self.linksave.outcome = Some(Outcome::Message("无法启动同步任务"));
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
                            Some(Outcome::Message("有同名 ROM，请先区分本机游戏名"));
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
        let (local, cart) = make("lite-r28", "中文测试");
        let (peer, other) = make("peer-r28", "Same ROM");
        let write = |root: &Path, cart: &Cart, value| {
            fs::write(root.join("Saves/GBA").join(format!("{}.sav", cart.stem)), vec![value; 32768]).unwrap();
        };
        write(&local, &cart, 1u8);
        assert!(matches!(execute(&local, &cart, None).unwrap(), Outcome::Message("已上传本机存档")));
        assert!(matches!(execute(&peer, &other, None).unwrap(), Outcome::Message("已下载云端存档，请在游戏内读档")));
        write(&peer, &other, 3u8);
        write(&local, &cart, 2u8);
        let ring = StateRing::new(&local, Platform::Gba, Core::Mgba, &cart.stem);
        ring.write_resume(b"older resume").unwrap();
        assert!(matches!(execute(&peer, &other, None).unwrap(), Outcome::Message("已上传本机存档")));
        let Outcome::Conflict(Some(version)) = execute(&local, &cart, None).unwrap() else { panic!("expected versioned conflict") };
        assert_eq!(crate::persist::read_sav(&local, Platform::Gba, &cart.stem).unwrap(), Some(vec![2; 32768]));
        assert_eq!(ring.read_resume().unwrap(), Some(b"older resume".to_vec()));
        assert!(matches!(execute(&local, &cart, Some((Direction::Download, Some(version)))).unwrap(),
            Outcome::Message("已下载云端存档，请在游戏内读档")));
        assert_eq!(crate::persist::read_sav(&local, Platform::Gba, &cart.stem).unwrap(), Some(vec![3; 32768]));
        assert!(ring.read_resume().unwrap().is_none());
        assert!(!marker(&local, Platform::Gba, &cart.stem).exists());
    }
}
