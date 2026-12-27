use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, OnceLock};

use slot_store::{Cart, Platform};

pub(crate) enum Event {
    Status(String),
    Installed(PathBuf, PathBuf),
    Finished(String),
}

pub(crate) struct Job {
    pub events: Receiver<Event>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    pub fn cancel(&self) { self.cancel.store(true, Ordering::Relaxed); }
}

impl Drop for Job {
    fn drop(&mut self) { self.cancel(); }
}

pub(crate) fn start(root: PathBuf, carts: Vec<Cart>) -> std::io::Result<Job> {
    let (tx, events) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = Arc::clone(&cancel);
    std::thread::Builder::new().name("slot-labels".into()).spawn(move || {
        let result = download(&root, carts, &tx, &stop);
        let _ = tx.send(Event::Finished(result.unwrap_or_else(|e| e)));
    })?;
    Ok(Job { events, cancel })
}

fn names() -> &'static HashMap<u32, &'static str> {
    static NAMES: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    NAMES.get_or_init(|| include_str!("../../../assets/label-roms.tsv").lines().filter_map(|l| {
        let (crc, name) = l.split_once('\t')?;
        Some((u32::from_str_radix(crc, 16).ok()?, name))
    }).collect())
}

fn crc_of(path: &Path) -> std::io::Result<u32> {
    slot_store::rom::with_reader(path, |f, _, _| {
    let mut crc = crc32fast::Hasher::new();
    let mut buf = [0; 32 * 1024];
    loop {
        let count = f.read(&mut buf)?;
        if count == 0 { return Ok(crc.finalize()); }
        crc.update(&buf[..count]);
    }
    })
}

fn url_component(name: &str) -> String {
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn label_path(root: &Path, cart: &Cart) -> Option<PathBuf> {
    let dir = cart.platform.dir_name();
    let rel = cart.rom.strip_prefix(root.join("Games").join(dir)).ok()?;
    Some(root.join("Labels").join(dir).join(rel).with_extension("png"))
}

#[cfg(feature="device")]
pub(crate) fn wired_route()->bool{
    std::fs::read_to_string("/proc/net/route").unwrap_or_default().lines().skip(1).any(|line|{
        let mut c=line.split_whitespace();
        let nic=c.next().unwrap_or("");
        !nic.starts_with("wl") && nic!="lo" && c.next()==Some("00000000")
    })
}

fn download(root: &Path, carts: Vec<Cart>, tx: &Sender<Event>, stop: &AtomicBool) -> Result<String, String> {
    let total = carts.len();
    if total == 0 { return Ok("No labels to download".into()); }
    let helper_name = if cfg!(windows) { "slot-art.exe" } else { "slot-art" };
    let helper = root.join("System").join(helper_name);
    // BaseOS can mount the data card without execute permissions.
    #[cfg(feature = "device")]
    let runtime = tempfile::tempdir_in("/tmp").map_err(|_| "Cannot create download tool runtime dir")?;
    #[cfg(feature = "device")]
    let helper = {
        use std::os::unix::fs::PermissionsExt;
        let executable = runtime.path().join("slot-art");
        std::fs::copy(helper, &executable).map_err(|_| "Copy System/slot-art again")?;
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700))
            .map_err(|_| "Cannot start cover download tool")?;
        executable
    };
    let online = Command::new(&helper).arg("index").output().ok()
        .filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok());
    let index = |text: &str| -> HashMap<u32,(String,String)> {
        text.lines().filter_map(|line| {
            let mut fields=line.split('\t');
            Some((u32::from_str_radix(fields.next()?,16).ok()?,(fields.next()?.to_owned(),fields.next()?.to_owned())))
        }).collect()
    };
    let mut art=index(include_str!("../../../assets/official-art.tsv"));
    if let Some(online)=online {art.extend(index(&online));}
    let mut added = 0;
    let mut missed = 0;
    for (idx, cart) in carts.into_iter().enumerate() {
        if stop.load(Ordering::Relaxed) { return Ok(format!("Stopped; {added} downloaded")); }
        let _ = tx.send(Event::Status(format!("{}/{} · {}", idx + 1, total, cart.stem)));
        if cart.label.as_ref().is_some_and(|p| p.is_file()) { continue; }
        let Some(path) = label_path(root, &cart) else { missed += 1; continue; };
        if path.exists() { continue; }
        let Ok(crc) = crc_of(&cart.rom) else {missed+=1;continue;};
        let name = names().get(&crc).copied().unwrap_or(&cart.stem);
        match fetch(cart.platform, name, &path, stop, &helper, art.get(&crc)) {
            Ok(true) => {
                added += 1;
                let _ = tx.send(Event::Installed(cart.rom, path));
            }
            Ok(false) => missed += 1,
            Err(e) => return Err(format!("{e} · {added} downloaded")),
        }
    }
    Ok(format!("Downloaded {added}, unmatched {missed}"))
}

fn fetch(platform: Platform, title: &str, target: &Path, stop: &AtomicBool, helper: &Path, official: Option<&(String,String)>) -> Result<bool, String> {
    let (repo, types) = match platform {
        Platform::Fc => ("Nintendo_-_Nintendo_Entertainment_System", ["Named_Boxarts","Named_Titles"]),
        Platform::Sfc => ("Nintendo_-_Super_Nintendo_Entertainment_System", ["Named_Boxarts","Named_Titles"]),
        Platform::Gba => ("Nintendo_-_Game_Boy_Advance", ["Named_Titles", "Named_Boxarts"]),
        Platform::Gb => ("Nintendo_-_Game_Boy", ["Named_Boxarts", "Named_Titles"]),
        Platform::Gbc => ("Nintendo_-_Game_Boy_Color", ["Named_Boxarts", "Named_Titles"]),
    };
    let safe = title.replace(['&', '*', '/', ':', '`', '<', '>', '?', '\\', '|', '"'], "_");
    let name = url_component(&safe);
    let parent = target.parent().ok_or("标签路径无效")?;
    std::fs::create_dir_all(parent).map_err(|_| "无法创建标签目录")?;
    let mut urls=Vec::new();
    if helper.is_file() {
        if let Some((real,logo))=official {
            for path in [real,logo] {
                if let Some(stem)=path.strip_suffix(".png") {
                    urls.push(format!("https://art.slot-cfw.fyi/{stem}.webp"));
                    urls.push(format!("https://art.slot-cfw.fyi/{path}"));
                }
            }
        }
    }
    urls.extend(types.map(|folder|format!("https://raw.githubusercontent.com/libretro-thumbnails/{repo}/master/{folder}/{name}.png")));
    for url in urls {
        if stop.load(Ordering::Relaxed) { return Ok(false); }
        let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|_| "无法写入标签目录")?;
        let mut cmd=if helper.is_file() {
            let mut cmd=Command::new(helper);cmd.arg(&url).arg(tmp.path());cmd
        } else {
            let mut cmd=Command::new("curl");cmd.args(["--disable","-gsSL","--proto","=https","--proto-redir","=https","--connect-timeout","6","--max-time","18","--max-filesize","8388608","-w","%{http_code}","-o"]).arg(tmp.path()).arg(&url);cmd
        };
        #[cfg(windows)]
        {use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
        let output=cmd.output().map_err(|_|"无法启动封面下载工具")?;
        if !output.status.success() { return Err("无法连接图库，请检查网络与日期".into()); }
        match output.stdout.as_slice() {
            b"404" => continue,
            b"200" => {},
            _ => return Err("图库暂时无法提供图片".into()),
        }
        if !valid_png(tmp.path()) { return Err("图库图片无效".into()); }
        tmp.flush().and_then(|_| tmp.as_file().sync_all()).map_err(|_| "标签写入失败")?;
        match tmp.persist_noclobber(target) {
            Ok(_) => return Ok(true),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
            // Some FAT kernels implement neither RENAME_NOREPLACE nor hard links.
            // Reserve a new name, then atomically replace our own empty reservation.
            #[cfg(target_os = "linux")]
            Err(e) if matches!(e.error.raw_os_error(), Some(libc::EOPNOTSUPP | libc::EINVAL | libc::EPERM | libc::ENOSYS)) => {
                match std::fs::OpenOptions::new().write(true).create_new(true).open(target) {
                    Ok(file) => drop(file),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
                    Err(_) => return Err("无法写入标签目录".into()),
                }
                if e.file.persist(target).is_err() {
                    let _ = std::fs::remove_file(target);
                    return Err("无法保存标签".into());
                }
                return Ok(true);
            }
            Err(_) => return Err("无法保存标签".into()),
        }
    }
    Ok(false)
}

fn valid_png(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else { return false; };
    let mut head = [0; 24];
    if file.read_exact(&mut head).is_err() || &head[..8] != b"\x89PNG\r\n\x1a\n" || &head[12..16] != b"IHDR" { return false; }
    let width = u32::from_be_bytes(head[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(head[20..24].try_into().unwrap());
    width != 0 && height != 0 && u64::from(width) * u64::from(height) <= 4_194_304 && slot_ui::decode_png(path).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_rom_gets_its_crc_title_and_keeps_its_subdirectory() {
        let dir = tempfile::tempdir().unwrap();
        let subdir = dir.path().join("Games/GB/精选");
        std::fs::create_dir_all(&subdir).unwrap();
        std::fs::write(subdir.join("游戏.gb"), b"123456789").unwrap();
        let cart = slot_store::scan(dir.path()).unwrap().remove(0);
        assert_eq!(crc_of(&cart.rom).unwrap(), 0xcbf43926);
        assert_eq!(names().get(&0xa93e125b), Some(&"Game Boy Gallery (Japan) (SGB Enhanced)"));
        assert_eq!(label_path(dir.path(), &cart).unwrap(), dir.path().join("Labels/GB/精选/游戏.png"));
    }

    #[test]
    #[ignore = "requires a reachable libretro image server"]
    fn downloads_an_actual_label_and_keeps_an_existing_png() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("游戏.png");
        let title = names().get(&0xa93e125b).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(fetch(Platform::Gb, title, &target, &cancel, Path::new(""), None).unwrap());
        assert!(valid_png(&target));
        std::fs::write(&target, b"user label").unwrap();
        assert!(!fetch(Platform::Gb, title, &target, &cancel, Path::new(""), None).unwrap());
        assert_eq!(std::fs::read(&target).unwrap(), b"user label");
    }
    #[test]
    #[ignore = "requires the host slot-art helper and access to the official gallery"]
    fn official_gallery_installs_png_for_renamed_game() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let system = root.join("System");
        std::fs::create_dir(&system).unwrap();
        let helper = std::env::var_os("SLOT_TEST_ART").unwrap();
        std::fs::copy(&helper, system.join("slot-art")).unwrap();
        #[cfg(windows)]
        std::fs::copy(&helper, system.join("slot-art.exe")).unwrap();
        let games = root.join("Games/GBA");
        std::fs::create_dir_all(&games).unwrap();
        std::fs::write(games.join("改名测试.gba"), [63,158,44,238]).unwrap();
        let carts = slot_store::scan(root).unwrap();
        let (tx, _events) = channel();
        let stop = AtomicBool::new(false);
        let result = download(root, carts.clone(), &tx, &stop).unwrap();
        assert_eq!(result, "已下载 1 张，未匹配 0 款");
        let target = root.join("Labels/GBA/改名测试.png");
        assert!(valid_png(&target));
        std::fs::write(&target, b"user label").unwrap();
        download(root, carts, &tx, &stop).unwrap();
        assert_eq!(std::fs::read(target).unwrap(), b"user label");
    }}
