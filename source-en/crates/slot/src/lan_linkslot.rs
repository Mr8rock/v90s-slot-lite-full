use super::*;
use std::io::{Read, Write};

// linkSlot's SCX4 cartridge transfer, restricted to battery saves.
const MAGIC: &[u8] = b"SCX4";
const OFFER: u8 = 1;
const ACCEPT: u8 = 2;
const REJECT: u8 = 3;
const DATA: u8 = 4;
const DONE: u8 = 5;
const ACK: u8 = 6;
const CANCEL: u8 = 7;
const SAV: u8 = 4;
const CHUNK: usize = 32 * 1024;

fn write_frame(stream: &mut TcpStream, kind: u8, payload: &[u8]) -> io::Result<()> {
    let size = u16::try_from(payload.len() + 5).map_err(|_| fail("Transfer packet too large"))?;
    stream.write_all(&size.to_be_bytes())?;
    stream.write_all(MAGIC)?;
    stream.write_all(&[kind])?;
    stream.write_all(payload)
}

fn read_frame(stream: &mut TcpStream) -> io::Result<(u8, Vec<u8>)> {
    let mut size = [0; 2];
    stream.read_exact(&mut size)?;
    let size = u16::from_be_bytes(size) as usize;
    if !(5..=CHUNK + 14).contains(&size) {
        return Err(fail("Invalid linkSlot packet length"));
    }
    let mut packet = vec![0; size];
    stream.read_exact(&mut packet)?;
    if &packet[..4] != MAGIC {
        return Err(fail("No linkSlot save transfer protocol received"));
    }
    Ok((packet[4], packet.split_off(5)))
}

fn platform_id(cart: &Cart) -> u8 {
    match cart.platform {
        slot_store::Platform::Gba => 0,
        slot_store::Platform::Gb => 1,
        slot_store::Platform::Gbc => 2,
        slot_store::Platform::Fc => 3,
        slot_store::Platform::Sfc => 4,
    }
}

fn offer(cart: &Cart, data_len: usize) -> io::Result<Vec<u8>> {
    let digest = crate::rom_id::digest_file(&cart.rom)?;
    let extension =
        slot_store::rom::with_reader(&cart.rom, |_, ext, _| Ok(ext.to_ascii_lowercase()))?;
    let name = cart.stem.as_bytes();
    if name.len() > 1024 {
        return Err(fail("Game name too long"));
    }
    let mut payload = vec![platform_id(cart), extension.len() as u8];
    payload.extend_from_slice(extension.as_bytes());
    payload.extend_from_slice(&(name.len() as u16).to_le_bytes());
    payload.extend_from_slice(name);
    payload.extend_from_slice(&(data_len as u64).to_le_bytes());
    payload.extend_from_slice(&digest);
    payload.extend_from_slice(&[1, SAV]);
    payload.extend_from_slice(&(data_len as u64).to_le_bytes());
    payload.extend_from_slice(&[0, 1, 0]); // no shell, save-only, core ignored for .sav
    Ok(payload)
}

struct Offer<'a> {
    platform: &'static str,
    name: &'a str,
    digest: &'a [u8],
    sav_size: usize,
}

fn parse_offer(mut payload: &[u8]) -> Option<Offer<'_>> {
    fn take<'a>(rest: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        let (start, end) = rest.split_at_checked(n)?;
        *rest = end;
        Some(start)
    }
    let header = take(&mut payload, 2)?;
    let platform = *["GBA", "GB", "GBC", "FC", "SFC"].get(header[0] as usize)?;
    take(&mut payload, header[1] as usize)?;
    let name_len = u16::from_le_bytes(take(&mut payload, 2)?.try_into().ok()?) as usize;
    let name = std::str::from_utf8(take(&mut payload, name_len)?).ok()?;
    take(&mut payload, 8)?;
    let digest = take(&mut payload, 32)?;
    let count = take(&mut payload, 1)?[0];
    let mut save = None;
    for _ in 0..count {
        let kind = take(&mut payload, 1)?[0];
        let size = u64::from_le_bytes(take(&mut payload, 8)?.try_into().ok()?);
        if kind == SAV {
            if save.is_some() || !(1..=LIMIT as u64).contains(&size) {
                return None;
            }
            save = Some(size as usize);
        }
    }
    if take(&mut payload, 1)?[0] != 0 {
        take(&mut payload, 5)?;
    }
    if !matches!(payload.first(), Some(1 | 2)) {
        return None;
    }
    Some(Offer {
        platform,
        name,
        digest,
        sav_size: save?,
    })
}

pub(super) fn run(
    stream: &mut TcpStream,
    root: &Path,
    carts: &[Cart],
    actions: &mpsc::Receiver<Input>,
    events: &mpsc::Sender<Event>,
    cancel: &Cancel,
) -> io::Result<&'static str> {
    let Input::Direction(outgoing) = next(actions)? else {
        return Err(fail("Choose a direction first"));
    };
    if outgoing {
        let _ = events.send(Event::Pick);
        let Input::Game(index) = next(actions)? else {
            return Err(fail("Select a game first"));
        };
        let cart = carts.get(index).ok_or_else(|| fail("Selected game not found"))?;
        let data = read_outgoing(root, cart)?;
        write_frame(stream, OFFER, &offer(cart, data.len())?)?;
        let (kind, mask) = read_frame(stream)?;
        if kind != ACCEPT
            || mask
                .first()
                .is_some_and(|mask| *mask != 0 && *mask & (1 << SAV) == 0)
        {
            return Err(fail("Peer did not accept the save"));
        }
        for (index, chunk) in data.chunks(CHUNK).enumerate() {
            let mut payload = vec![SAV];
            payload.extend_from_slice(&((index * CHUNK) as u64).to_le_bytes());
            payload.extend_from_slice(chunk);
            write_frame(stream, DATA, &payload)?;
        }
        write_frame(stream, DONE, &[])?;
        if read_frame(stream)?.0 != ACK {
            return Err(fail("Peer did not confirm write"));
        }
        Ok("Save exported")
    } else {
        let _ = events.send(Event::Receive);
        let (kind, payload) = read_frame(stream)?;
        let selection = (|| {
            let offer = (kind == OFFER)
                .then(|| parse_offer(&payload))
                .flatten()
                .ok_or_else(|| fail("Choose a transfer with an in-game save in linkSlot"))?;
            let cart = match_cart(carts, offer.platform, offer.name, offer.digest, cancel)?;
            let _ = events.send(Event::Confirm(cart.stem.clone()));
            if !matches!(next(actions)?, Input::Confirm(true)) {
                return Err(fail("Transfer cancelled"));
            }
            Ok((cart, offer.sav_size))
        })();
        let (cart, size) = match selection {
            Ok(selection) => selection,
            Err(error) => {
                let _ = write_frame(stream, REJECT, &[]);
                return Err(error);
            }
        };
        write_frame(stream, ACCEPT, &[1 << SAV])?;
        let mut bytes = Vec::with_capacity(size);
        loop {
            let (kind, frame) = read_frame(stream)?;
            match kind {
                DATA if frame.len() > 9 && frame[0] == SAV => {
                    let offset = u64::from_le_bytes(frame[1..9].try_into().unwrap());
                    let body = &frame[9..];
                    if offset != bytes.len() as u64 || bytes.len() + body.len() > size {
                        return Err(fail("Invalid save packet length or order"));
                    }
                    bytes.extend_from_slice(body);
                }
                DONE if bytes.len() == size => break,
                REJECT | CANCEL => return Err(fail("Peer cancelled")),
                _ => return Err(fail("Incomplete in-game save received")),
            }
        }
        if cancel.is_cancelled() {
            return Err(fail("Transfer cancelled"));
        }
        install(root, cart, &bytes)?;
        write_frame(stream, ACK, &[])?;
        Ok("Save imported; load it in-game")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_linkslot_offer_with_sav_and_resume_and_rejects_cart_only() {
        // platform, ext, name, sum, ROM digest, two assets, shell, mode, core.
        let mut payload=vec![0,3,b'g',b'b',b'a',1,0,b'A'];
        payload.extend(32772u64.to_le_bytes());
        payload.extend([42;32]);
        payload.extend([2,4]);
        payload.extend(4u64.to_le_bytes());
        payload.push(5);
        payload.extend(32768u64.to_le_bytes());
        payload.extend([0,1,0]);
        let offer=parse_offer(&payload).unwrap();
        assert_eq!((offer.platform,offer.name,offer.sav_size),("GBA","A",4));
        assert_eq!(offer.digest,&[42;32]);
        let mode=payload.len()-2;
        payload[mode]=0;
        assert!(parse_offer(&payload).is_none());
    }
}
