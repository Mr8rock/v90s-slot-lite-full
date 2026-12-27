use std::io::Read;
use std::path::Path;

use sha2::Sha256;

const BUFFER: usize = 1024 * 1024;

/// Raw SHA-256 of a ROM, used on the cable wire.
pub type Digest = [u8; 32];

pub fn digest_file(path: &Path) -> std::io::Result<Digest> {
    slot_store::rom::with_reader(path, |file, _, _| digest_reader(file))
}

pub fn digest_reader<R: Read>(mut reader: R) -> std::io::Result<Digest> {
    use sha2::Digest as _;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; BUFFER];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}
