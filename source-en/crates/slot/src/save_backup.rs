//! Two committed generations, bundled with a checksum so partial primary writes
//! never replace the last committed backup. No automatic filesystem repair.
use std::{io::{self,Read},path::{Path,PathBuf}};
use slot_store::{Platform,Core,StateRing,atomic_write};

const MAGIC:&[u8;8]=b"SLOTBAK1";
const LIMIT:usize=64*1024*1024;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Bundle {pub state:Option<Vec<u8>>,pub sav:Option<Vec<u8>>}
fn invalid(text:&str)->io::Error {io::Error::new(io::ErrorKind::InvalidData,text)}
fn checksum(bytes:&[u8])->u64 {bytes.iter().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(*b)).wrapping_mul(0x100000001b3))}
impl Bundle {
    fn encode(&self)->io::Result<Vec<u8>> {
        let a=self.state.as_deref().unwrap_or_default();let b=self.sav.as_deref().unwrap_or_default();
        if a.len()+b.len()>LIMIT {return Err(invalid("save backup too large"));}
        let mut out=MAGIC.to_vec();out.push(u8::from(self.state.is_some())|(u8::from(self.sav.is_some())<<1));
        out.extend_from_slice(&(a.len() as u64).to_le_bytes());out.extend_from_slice(&(b.len() as u64).to_le_bytes());out.extend_from_slice(a);out.extend_from_slice(b);
        out.extend_from_slice(&checksum(&out).to_le_bytes());Ok(out)
    }
    fn decode(bytes:&[u8])->io::Result<Self> {
        if bytes.len()<33||&bytes[..8]!=MAGIC {return Err(invalid("backup header invalid"));}
        let flags=bytes[8];let a=u64::from_le_bytes(bytes[9..17].try_into().unwrap());let b=u64::from_le_bytes(bytes[17..25].try_into().unwrap());
        if flags&!3!=0||a>LIMIT as u64||b>LIMIT as u64||a+b>LIMIT as u64||a+b+33!=bytes.len() as u64 {return Err(invalid("backup length invalid"));}
        let (a,b)=(a as usize,b as usize);
        if (flags&1==0&&a!=0)||(flags&2==0&&b!=0) {return Err(invalid("backup flags invalid"));}
        let end=bytes.len()-8;let expected=u64::from_le_bytes(bytes[end..].try_into().unwrap());
        if checksum(&bytes[..end])!=expected {return Err(invalid("backup checksum mismatch"));}
        Ok(Self{state:(flags&1!=0).then(||bytes[25..25+a].to_vec()),sav:(flags&2!=0).then(||bytes[25+a..25+a+b].to_vec())})
    }
}
fn dir(root:&Path,p:Platform,c:Core,stem:&str)->PathBuf {slot_store::progress_dir(root.join("Backups").join(p.dir_name()).join(c.as_str()), stem)}
fn read_bundle(path:&Path)->io::Result<Option<Bundle>> {
    let mut f=match std::fs::File::open(path) {Ok(f)=>f,Err(e)if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
    let mut bytes=Vec::new();f.by_ref().take((LIMIT+34) as u64).read_to_end(&mut bytes)?;
    Bundle::decode(&bytes).map(Some)
}
fn read_sav_strict(root:&Path,p:Platform,stem:&str)->io::Result<Option<Vec<u8>>> {
    for ext in ["sav","srm"] {
        match std::fs::read(crate::root::saves_dir(root).join(p.dir_name()).join(format!("{stem}.{ext}"))) {
            Ok(b)=>return Ok(Some(b)),Err(e)if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
        }
    } Ok(None)
}
fn existing(root:&Path,p:Platform,c:Core,stem:&str)->io::Result<Bundle> {
    Ok(Bundle{state:StateRing::new(root,p,c,stem).read_resume()?,sav:read_sav_strict(root,p,stem)?})
}
pub(crate) fn commit_battery_only(root: &Path, core: Core, stem: &str, data: &[u8]) -> io::Result<()> {
    return commit_platform_battery(root, Platform::Gba, core, stem, data);
}
pub(crate) fn commit_platform_battery(root:&Path, platform:Platform, core:Core, stem:&str,data:&[u8])->io::Result<()> {
    let folder = dir(root, platform, core, stem);
    std::fs::create_dir_all(&folder)?;
    let path = folder.join("current.bin");
    let bundle = Bundle { state: None, sav: Some(data.to_vec()) };
    atomic_write(&path, &bundle.encode()?)?;
    if read_bundle(&path)?.as_ref() != Some(&bundle) {
        return Err(invalid("phone import backup readback mismatch"));
    }
    Ok(())
}
fn raw_write(root:&Path,p:Platform,c:Core,stem:&str,state:Option<&[u8]>,sav:Option<&[u8]>)->io::Result<()> {
    if let Some(s)=state {StateRing::new(root,p,c,stem).write_resume(s)?;}
    if let Some(s)=sav {crate::persist::write_sav(root,p,stem,s)?;}
    if let Some(s)=state {if StateRing::new(root,p,c,stem).read_resume()?.as_deref()!=Some(s) {return Err(invalid("resume readback mismatch"));}}
    if let Some(s)=sav {if crate::persist::read_sav(root,p,stem)?.as_deref()!=Some(s) {return Err(invalid("save RAM readback mismatch"));}}
    Ok(())
}
pub fn flush(root:&Path,p:Platform,c:Core,stem:&str,state:Option<&[u8]>,sav:Option<&[u8]>)->io::Result<()> {
    crate::phone_transfer::ensure_idle(root,p,stem)?;
    if state.is_none()&&sav.is_none(){return Ok(());}
    // Never populate a missing mountpoint on internal storage after card removal.
    if !root.join("System").is_dir()||!root.join("Games").is_dir(){return Err(io::Error::new(io::ErrorKind::NotFound,"card is not mounted"));}
    let folder=dir(root,p,c,stem);std::fs::create_dir_all(&folder)?;
    let current=folder.join("current.bin");
    // Corrupt committed metadata blocks overwriting until the user checks it;
    // do not silently fall back to possibly half-written primary files.
    let old=match read_bundle(&current)? {Some(b)=>b,None=>existing(root,p,c,stem)?};
    let next=Bundle{state:state.map(Vec::from).or_else(||old.state.clone()),sav:sav.map(Vec::from).or_else(||old.sav.clone())};
    if old!=next&&(old.state.is_some()||old.sav.is_some()) {atomic_write(&folder.join("previous.bin"),&old.encode()?)?;}
    // Bootstrap the committed generation before changing either primary file.
    if !current.exists()&&(old.state.is_some()||old.sav.is_some()){atomic_write(&current,&old.encode()?)?;}
    raw_write(root,p,c,stem,state,sav)?;
    atomic_write(&current,&next.encode()?)?;
    if read_bundle(&current)?.as_ref()!=Some(&next){return Err(invalid("committed backup readback mismatch"));}
    Ok(())
}
pub fn previous(root:&Path,p:Platform,c:Core,stem:&str)->io::Result<Option<Bundle>> {read_bundle(&dir(root,p,c,stem).join("previous.bin"))}
pub fn restore(root:&Path,p:Platform,c:Core,stem:&str)->io::Result<()> {
    crate::phone_transfer::ensure_idle(root,p,stem)?;
    probe(root)?;
    let backup=previous(root,p,c,stem)?.ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"no previous backup"))?;
    if backup.state.is_none()&&backup.sav.is_none(){return Err(invalid("backup has no progress"));}
    let folder=dir(root,p,c,stem);let current=existing(root,p,c,stem)?;
    if current==backup {return atomic_write(&folder.join("current.bin"),&backup.encode()?);}
    // Preserve what is being replaced, separately from the previous generation.
    atomic_write(&folder.join("before-restore.bin"),&current.encode()?)?;
    raw_write(root,p,c,stem,backup.state.as_deref(),backup.sav.as_deref())?;
    atomic_write(&folder.join("current.bin"),&backup.encode()?)?;
    Ok(())
}
pub fn probe(root:&Path)->io::Result<()> {
    if !root.join("System").is_dir()||!root.join("Games").is_dir(){return Err(io::Error::new(io::ErrorKind::NotFound,"card is not mounted"));}
    let path=root.join("Config").join(format!(".save-probe-{}",std::process::id()));
    let token=b"Slot save probe";atomic_write(&path,token)?;
    let read=std::fs::read(&path);let cleanup=std::fs::remove_file(&path);
    if read?.as_slice()!=token {return Err(invalid("card probe readback mismatch"));}cleanup
}
