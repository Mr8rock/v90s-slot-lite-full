//! Exchange raw GBA battery saves with the phone. A pending import is
//! replayable after power loss and never depends on the phone file after staging.
use sha1::Sha1;
use sha2::{Digest, Sha256};
use slot_store::{atomic_write, progress_dir, Core, Platform};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const PLATFORM: Platform = Platform::Gba;
const CORES: [Core; 2] = [Core::Mgba, Core::Gpsp];
const MAX_SAVE: usize = 131072;

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

pub(crate) fn exchange_name(rom: &Path) -> io::Result<String> {
    slot_store::rom::with_reader(rom, |file, _, _| {
    let mut hash = Sha1::new();
    let mut count = 0u64;
    let mut buf = vec![0u8; 128 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        count += n as u64;
    }
    if count == 0 {
        return Err(invalid("Game file is empty"));
    }
    Ok(format!("{:x}-{count}.sav", hash.finalize()))
    })
}

fn bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut data = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut data)?;
    if data.len() > limit {
        return Err(invalid("File exceeds supported size"));
    }
    Ok(data)
}

fn battery(path: &Path) -> io::Result<Vec<u8>> {
    let bytes = bounded(path, MAX_SAVE)?;
    if !matches!(bytes.len(), 512 | 8192 | 32768 | 65536 | 131072) {
        return Err(invalid("Only standard GBA battery save sizes are supported"));
    }
    Ok(bytes)
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn verified_write(path: &Path, data: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    atomic_write(path, data)?;
    if bounded(path, data.len())? != data {
        return Err(invalid("Save write verification failed"));
    }
    Ok(())
}

fn archive_dir(root: &Path, stem: &str) -> PathBuf {
    progress_dir(root.join("Backups/PhoneTransfer/GBA"), stem)
}

fn reserve_dir(parent: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(parent)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    for seq in 0u32.. {
        let path = parent.join(format!("{stamp}-{seq}"));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("Cannot create backup directory"))
}

// Keep album entries. Only automatic resumes and their backup generations
// can silently substitute the progress being imported.
fn replaced_files(root: &Path, stem: &str) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    for ext in ["sav", "srm"] {
        files.push((
            root.join("Saves/GBA").join(format!("{stem}.{ext}")),
            format!("battery.{ext}"),
        ));
    }
    for core in CORES {
        let name = core.as_str();
        let states = progress_dir(root.join("States/GBA").join(name), stem);
        for file in ["resume.state", "resume.png"] {
            files.push((states.join(file), format!("{name}/{file}")));
        }
        let backups = progress_dir(root.join("Backups/GBA").join(name), stem);
        for file in ["current.bin", "previous.bin", "before-restore.bin"] {
            files.push((backups.join(file), format!("{name}/{file}")));
        }
    }
    files
}

fn pending(root: &Path, stem: &str) -> PathBuf {
    archive_dir(root, stem).join("pending")
}

pub(crate) fn ensure_idle(root: &Path, platform: Platform, stem: &str) -> io::Result<()> {
    if platform == PLATFORM && pending(root, stem).try_exists()? {
        return Err(invalid("Phone save import incomplete; retry in Transfer menu"));
    }
    Ok(())
}

fn finish(root: &Path, stem: &str, rom_name: &str, record: &[u8]) -> io::Result<()> {
    let record = std::str::from_utf8(record).map_err(|_| invalid("Transfer record corrupted"))?;
    let parts: Vec<_> = record.lines().collect();
    if parts.len() != 3
        || parts[1] != rom_name
        || parts[0].is_empty()
        || !parts[0].bytes().all(|b| b.is_ascii_digit() || b == b'-')
    {
        return Err(invalid("Transfer record does not match this game"));
    }
    let data = battery(&archive_dir(root, stem).join(parts[0]).join("incoming.sav"))?;
    if format!("{:x}", Sha256::digest(&data)) != parts[2] {
        return Err(invalid("Pending save failed verification"));
    }
    // The exact files about to change are already in the durable archive.
    // Never delete the active battery file: replace it atomically last.
    for (path, archived) in replaced_files(root, stem) {
        if archived == "battery.sav" {
            continue;
        }
        optional(fs::remove_file(path))?;
    }
    for core in CORES {
        crate::save_backup::commit_battery_only(root, core, stem, &data)?;
    }
    verified_write(&root.join("Saves/GBA").join(format!("{stem}.sav")), &data)?;
    fs::remove_file(pending(root, stem))?;
    Ok(())
}

pub(crate) fn recover(root: &Path, stem: &str, rom: &Path) -> io::Result<()> {
    if let Some(record) = optional(bounded(&pending(root, stem), 512))? {
        crate::save_backup::probe(root)?;
        finish(root, stem, &exchange_name(rom)?, &record)?;
    }
    Ok(())
}

pub(crate) fn run(root: &Path, stem: &str, rom: &Path, import: bool) -> io::Result<&'static str> {
    crate::save_backup::probe(root)?;
    let name = exchange_name(rom)?;
    if let Some(record) = optional(bounded(&pending(root, stem), 512))? {
        finish(root, stem, &name, &record)?;
        return Ok("Resumed the interrupted import");
    }
    let exchange = root.join("Transfer/GBA").join(&name);
    let local = root.join("Saves/GBA").join(format!("{stem}.sav"));
    if !import {
        let data = match optional(battery(&local))? {
            Some(data) => data,
            None => battery(&local.with_extension("srm"))?,
        };
        if let Some(old) = optional(bounded(&exchange, 2 * 1024 * 1024))? {
            if data == old {
                return Ok("Transferred files match the handheld");
            }
            let backup = reserve_dir(&archive_dir(root, stem))?;
            verified_write(&backup.join("exchange-before.sav"), &old)?;
        }
        verified_write(&exchange, &data)?;
        return Ok("Exported to Transfer/GBA");
    }
    import_staged(root, stem, &name, &exchange)
}

pub(crate) fn outgoing(root: &Path, stem: &str) -> io::Result<Vec<u8>> {
    let local = root.join("Saves/GBA").join(format!("{stem}.sav"));
    match optional(battery(&local))? {
        Some(data) => Ok(data),
        None => battery(&local.with_extension("srm")),
    }
}

pub(crate) fn import_staged(root: &Path, stem: &str, name: &str, exchange: &Path) -> io::Result<&'static str> {
    crate::save_backup::probe(root)?;
    let local = root.join("Saves/GBA").join(format!("{stem}.sav"));
    let data = battery(exchange)?;
    // An existing raw file tells us the size expected by this game/core.
    for ext in ["sav", "srm"] {
        if let Some(existing) = optional(fs::metadata(local.with_extension(ext)))? {
            if existing.len() != data.len() as u64 {
                return Err(invalid("Save sizes differ; kept handheld progress"));
            }
            break;
        }
    }
    let backup = reserve_dir(&archive_dir(root, stem))?;
    for (path, archived) in replaced_files(root, stem) {
        if let Some(bytes) = optional(bounded(&path, 64 * 1024 * 1024 + 33))? {
            verified_write(&backup.join(archived), &bytes)?;
        }
    }
    verified_write(&backup.join("incoming.sav"), &data)?;
    let generation = backup.file_name().unwrap().to_str().unwrap();
    let record = format!("{generation}\n{name}\n{:x}\n", Sha256::digest(&data));
    verified_write(&pending(root, stem), record.as_bytes())?;
    finish(root, stem, &name, record.as_bytes())?;
    Ok("Import complete; load it in-game next time")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{persist, save_backup};
    use tempfile::{tempdir, TempDir};

    struct Card {
        dir: TempDir,
        rom: PathBuf,
        exchange: PathBuf,
        local: PathBuf,
    }
    impl Card {
        fn new() -> Self {
            let dir = tempdir().unwrap();
            let root = dir.path();
            for path in ["Games/GBA", "Config", "System", "Saves/GBA", "Transfer/GBA"] {
                fs::create_dir_all(root.join(path)).unwrap();
            }
            let rom = root.join("Games/GBA/test.gba");
            fs::write(&rom, b"abc").unwrap();
            let local = root.join("Saves/GBA/test.sav");
            let exchange = root.join("Transfer/GBA/a9993e364706816aba3e25717850c26c9cd0d89d-3.sav");
            Card {
                dir,
                rom,
                exchange,
                local,
            }
        }
        fn run(&self, import: bool) -> io::Result<&'static str> {
            run(self.dir.path(), "test", &self.rom, import)
        }
    }

    #[test]
    fn export_reads_srm_and_preserves_previous_exchange() {
        let card = Card::new();
        fs::write(card.local.with_extension("srm"), [3; 512]).unwrap();
        fs::write(&card.exchange, [2; 512]).unwrap();
        card.run(false).unwrap();
        assert_eq!(fs::read(&card.exchange).unwrap(), vec![3; 512]);
        let prev = fs::read_dir(archive_dir(card.dir.path(), "test"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read(prev.join("exchange-before.sav")).unwrap(),
            vec![2; 512]
        );
        assert_eq!(card.run(false).unwrap(), "Transferred files match the handheld");
    }

    #[test]
    fn import_replaces_both_resume_generations_and_keeps_manual_album_and_archive() {
        let card = Card::new();
        let root = card.dir.path();
        for core in CORES {
            for version in [1u8, 2] {
                persist::flush(
                    root,
                    PLATFORM,
                    core,
                    "test",
                    Some(&[version; 16]),
                    Some(&[version; 512]),
                )
                .unwrap();
            }
            slot_store::StateRing::new(root, PLATFORM, core, "test")
                .push(&[9; 16], &[], "2026-12-04_10-00-00")
                .unwrap();
        }
        fs::write(&card.exchange, [3; 512]).unwrap();
        card.run(true).unwrap();
        let archive = fs::read_dir(archive_dir(root, "test"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(fs::read(archive.join("battery.sav")).unwrap(), vec![2; 512]);
        assert_eq!(fs::read(&card.local).unwrap(), vec![3; 512]);
        for core in CORES {
            assert_eq!(
                persist::read_resume(root, PLATFORM, core, "test").unwrap(),
                None
            );
            assert!(save_backup::previous(root, PLATFORM, core, "test")
                .unwrap()
                .is_none());
            assert_eq!(
                fs::read(archive.join(core.as_str()).join("resume.state")).unwrap(),
                vec![2; 16]
            );
            assert_eq!(
                slot_store::StateRing::new(root, PLATFORM, core, "test")
                    .list()
                    .unwrap()
                    .len(),
                1
            );
            persist::flush(root, PLATFORM, core, "test", None, Some(&[4; 512])).unwrap();
            let before = save_backup::previous(root, PLATFORM, core, "test")
                .unwrap()
                .unwrap();
            assert!(before.state.is_none());
            assert_eq!(before.sav.unwrap(), vec![3; 512]);
        }
    }

    #[test]
    fn incompatible_size_or_missing_file_leave_original_untouched() {
        let card = Card::new();
        fs::write(&card.local, [1; 512]).unwrap();
        assert!(card.run(true).is_err());
        for n in [0, 513, 8192] {
            fs::write(&card.exchange, vec![2; n]).unwrap();
            assert!(card.run(true).is_err());
            assert_eq!(fs::read(&card.local).unwrap(), vec![1; 512]);
            assert!(!archive_dir(card.dir.path(), "test").exists());
        }
    }

    #[test]
    fn interrupted_import_blocks_game_writes_and_replays_verified_staging() {
        let card = Card::new();
        let root = card.dir.path();
        let folder = archive_dir(root, "test");
        let staged = folder.join("1-0/incoming.sav");
        let data = [7u8; 512];
        verified_write(&staged, &data).unwrap();
        let record = format!(
            "1-0\n{}\n{:x}\n",
            exchange_name(&card.rom).unwrap(),
            Sha256::digest(data)
        );
        verified_write(&pending(root, "test"), record.as_bytes()).unwrap();
        assert!(persist::flush(root, PLATFORM, Core::Mgba, "test", Some(b"old"), None).is_err());
        assert!(save_backup::restore(root, PLATFORM, Core::Mgba, "test").is_err());
        fs::write(&staged, [9; 512]).unwrap();
        assert!(recover(root, "test", &card.rom).is_err());
        assert!(!card.local.exists());
        fs::write(&staged, data).unwrap();
        fs::write(&card.rom, b"xyz").unwrap();
        assert!(recover(root, "test", &card.rom).is_err());
        fs::write(&card.rom, b"abc").unwrap();
        recover(root, "test", &card.rom).unwrap();
        assert_eq!(fs::read(&card.local).unwrap(), data);
        assert!(!pending(root, "test").exists());
    }
}
