use crate::Platform;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

pub fn is_zip(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))
}

pub fn platform(path: &Path) -> Option<Platform> {
    path.ancestors().find_map(|p| {
        let name = p.file_name()?.to_str()?;
        if !p.parent()?.file_name()?.eq_ignore_ascii_case("Games") { return None; }
        Platform::ALL.into_iter().find(|s| name.eq_ignore_ascii_case(s.dir_name()))
    })
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

// Only open the central directory and the selected member. No archive paths are extracted.
pub fn with_reader<T>(path: &Path, read: impl FnOnce(&mut dyn Read, &str, u64) -> io::Result<T>) -> io::Result<T> {
    let mut file = File::open(path)?;
    if !is_zip(path) {
        let size = file.metadata()?.len();
        return read(&mut file, path.extension().and_then(|e| e.to_str()).unwrap_or(""), size);
    }
    let system = platform(path).ok_or_else(|| invalid("ZIP must be in Games/<platform>"))?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut found = None;
    for name in archive.file_names() {
        if name.split('/').any(|part| part.starts_with('.') || part == "__MACOSX") { continue; }
        let ext = Path::new(name).extension().and_then(|s| s.to_str()).unwrap_or("");
        if system.extensions().iter().any(|e| ext.eq_ignore_ascii_case(e)) {
            if found.is_some() { return Err(invalid("ZIP contains several game images")); }
            found = Some((name.to_owned(), ext.to_ascii_lowercase()));
        }
    }
    let (name, ext) = found.ok_or_else(|| invalid("ZIP contains no compatible game"))?;
    let entry = archive.by_name(&name)?;
    let size = entry.size();
    if !(1..=64*1024*1024).contains(&size) { return Err(invalid("invalid ROM size")); }
    let mut bounded = entry.take(size + 1);
    read(&mut bounded, &ext, size)
}

pub fn read_at(path: &Path, off: u64, buf: &mut [u8]) -> io::Result<()> {
    with_reader(path, |reader, _, _| {
        io::copy(&mut reader.take(off), &mut io::sink())?;
        reader.read_exact(buf)
    })
}
