use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::gba::header_title_code;
use crate::platform::Platform;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cart {
    pub platform: Platform,
    pub stem: String,
    pub rom: PathBuf,
    pub label: Option<PathBuf>,
    pub title: String,
    pub code: String,
    pub shell: Option<crate::ShellChoice>,
}

impl Cart {
    pub fn read_header(&mut self) {
        if self.platform.tv() {return;}
        match self.platform {
            Platform::Gba => {
                if let Some((title, code)) = header_title_code(&self.rom) {
                    self.title = title;
                    self.code = code;
                }
            }
            _ => {
                if let Some(title) = crate::gb::title(&self.rom) {
                    self.title = title;
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "io: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e)
    }
}

pub fn scan(root: &Path) -> Result<Vec<Cart>, StoreError> {
    let read = |file: &str| std::fs::read_to_string(root.join(file)).unwrap_or_default();
    let shells = crate::cart_shell::layered(
        &read(crate::CART_SHELL_FILE),
        &read(crate::LABELS_SHELL_FILE),
    );
    let mut carts = Vec::new();
    for platform in Platform::ALL {
        let dir = root.join("Games").join(platform.dir_name());
        let entries = rom_entries(&dir);
        let labels_dir = root.join("Labels").join(platform.dir_name());
        let labels = listing(&labels_dir);
        for entry in entries {
            let rom = entry.path();
            if is_hidden(&rom) || !platform.accepts(&rom) || !is_file(&entry) {
                continue;
            }
            let Some(stem) = rom.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let nested_labels = rom.parent().and_then(|parent| parent.strip_prefix(&dir).ok())
                .filter(|rel| !rel.as_os_str().is_empty()).map(|rel| labels_dir.join(rel));
            let label_name = format!("{stem}.png").to_lowercase();
            let label = nested_labels.and_then(|folder| listing(&folder).get(&label_name).map(|name| folder.join(name)))
                .or_else(|| labels.get(&label_name).map(|name| labels_dir.join(name)));
            carts.push(Cart {
                platform,
                stem: stem.to_string(),
                title: String::new(),
                code: String::new(),
                shell: shells.get(&crate::cart_shell::key(stem)).copied(),
                label,
                rom,
            });
        }
    }
    carts.sort_by(|a, b| {
        (a.platform as u8, sort_key(&a.stem)).cmp(&(b.platform as u8, sort_key(&b.stem)))
    });
    eprintln!("slot: scan: {} games under {}", carts.len(), root.join("Games").display());
    let mut report = format!("Slot R16 library scan: {} games\nExpected: Games/GBA, Games/GB, Games/GBC, Games/FC, Games/SFC (including subfolders).\nSupported: .gba / .gb / .gbc / .nes / .fds / .smc / .sfc and single-game ZIP.\n", carts.len());
    for c in &carts { report.push_str(&format!("{}\t{}\t{}\n", c.platform.dir_name(), initial(&c.stem), c.rom.strip_prefix(root).unwrap_or(&c.rom).display())); }
    let logs = root.join("Logs");
    if let Err(e) = std::fs::create_dir_all(&logs).and_then(|_| std::fs::write(logs.join("slot-library.log"), report)) { eprintln!("slot: library report: {e}"); }
    Ok(carts)
}

pub fn listing(dir: &Path) -> HashMap<String, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return HashMap::new();
    };
    entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .map(|name| (name.to_lowercase(), name))
        .collect()
}

fn is_file(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(t) if t.is_symlink() => entry.path().is_file(),
        Ok(t) => t.is_file(),
        Err(_) => false,
    }
}

/// Sorting and all navigation share the same pinyin/ASCII initial.
pub fn sort_key(stem: &str) -> (u8, String) {
    let letter = initial(stem);
    let group = if letter == '#' { 0 } else { 1 };
    (group, format!("{letter}{}", stem.trim().to_uppercase()))
}

pub fn initial(stem: &str) -> char {
    crate::title_search::initial(stem).unwrap_or('#')
}

fn rom_entries(dir: &Path) -> Vec<std::fs::DirEntry> {
    let mut pending = vec![dir.to_path_buf()];
    let mut files = Vec::new();
    while let Some(folder) = pending.pop() {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound { eprintln!("slot: scan: {}: {e}", folder.display()); }
                continue;
            }
        };
        for entry in entries {
            let entry = match entry { Ok(entry) => entry, Err(e) => { eprintln!("slot: scan entry: {e}"); continue; } };
            if is_hidden(&entry.path()) { continue; }
            // Do not follow directory symlinks: avoids cycles and scanning outside Games.
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) { pending.push(entry.path()); }
            else { files.push(entry); }
        }
    }
    files
}

pub fn is_hidden(p: &Path) -> bool {
    p.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.'))
}
