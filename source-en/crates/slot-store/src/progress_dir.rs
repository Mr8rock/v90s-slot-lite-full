use std::path::PathBuf;

/// FAT cannot create directories with a final space or period. Keep the ROM
/// and its ordinary .sav / .png filenames intact. A dedicated hidden tree
/// keeps "Game", "Game " and "Game." distinct even on a case-insensitive card.
pub fn progress_dir(parent: PathBuf, stem: &str) -> PathBuf {
    if !stem.ends_with([' ', '.']) {
        return parent.join(stem);
    }
    let mut safe = parent.join(".slot-names");
    for chunk in stem.as_bytes().chunks(80) {
        let part: String = chunk.iter().map(|b| format!("{b:02x}")).collect();
        safe.push(part);
    }
    safe.push("data");
    if !safe.exists()
        && stem != "."
        && stem != ".."
        && std::fs::read_dir(&parent)
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| {
                e.file_name() == std::ffi::OsStr::new(stem)
                    && e.file_type().is_ok_and(|t| t.is_dir())
            })
    {
        return parent.join(stem);
    }
    safe
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fat_aliases_use_separate_safe_paths() {
        let p = PathBuf::from("States/GBA/mgba");
        let dirs = ["Game", "Game.", "Game ", "Long title.. "].map(|s| progress_dir(p.clone(), s));
        assert_eq!(dirs[0], p.join("Game"));
        for (i, dir) in dirs.iter().enumerate() {
            assert!(!dirs[..i].contains(dir));
            assert!(!dir.to_string_lossy().ends_with(['.', ' ']));
        }
    }
}
