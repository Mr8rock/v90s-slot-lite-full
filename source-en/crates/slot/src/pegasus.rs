use sha2::{Digest, Sha256};
use slot_store::{Cart, Platform, Core, StateRing, atomic_write};
use std::{fs, io::{self, Read, Write}, net::{Ipv4Addr,TcpListener,TcpStream,Shutdown,UdpSocket}, path::Path, sync::mpsc, time::Duration};

pub(crate) const PORT:u16=45178;
const LIMIT:usize=1024*1024;
fn invalid(s:&str)->io::Error { io::Error::other(s) }
pub(crate) fn send(s:&mut TcpStream,b:&[u8])->io::Result<()> {
    s.write_all(&(b.len() as u32).to_be_bytes())?;s.write_all(b)
}
pub(crate) fn read(s:&mut TcpStream,max:usize)->io::Result<Vec<u8>> {
    let mut h=[0;4];s.read_exact(&mut h)?;let n=u32::from_be_bytes(h) as usize;
    if n>max{return Err(invalid("Data out of range"))}
    let mut data=vec![0;n];s.read_exact(&mut data)?;Ok(data)
}
pub(crate) fn text(s:&mut TcpStream)->io::Result<String> {String::from_utf8(read(s,2048)?).map_err(|_|invalid("Name encoding error"))}
fn key(c:&Cart)->String {format!("{}/{}",c.platform.dir_name(),c.stem)}
fn import(root:&Path,c:&Cart,data:&[u8])->io::Result<()> {
    if data.is_empty(){return Err(invalid("Save is empty"))}
    crate::save_backup::probe(root)?;
    if c.platform==Platform::Gba {
        let mut temp=tempfile::NamedTempFile::new_in(root.join("Config"))?;
        temp.write_all(data)?;temp.flush()?;
        crate::phone_transfer::recover(root,&c.stem,&c.rom)?;
        let hash=crate::phone_transfer::exchange_name(&c.rom)?;
        crate::phone_transfer::import_staged(root,&c.stem,&hash,temp.path())?;
    } else {
        if let Some(old)=crate::persist::read_sav(root,c.platform,&c.stem)? {
            if old.len()!=data.len(){return Err(invalid("Save sizes differ; kept original progress"))}
            let dir=root.join("Backups/Pegasus").join(c.platform.dir_name()).join(&c.stem);
            fs::create_dir_all(&dir)?;
            atomic_write(&dir.join(format!("{:x}.sav",Sha256::digest(&old))),&old)?;
        }
        StateRing::new(root,c.platform,Core::Mgba,&c.stem).retire_resume("pegasus")?;
        crate::persist::write_sav(root,c.platform,&c.stem,data)?;
        crate::save_backup::commit_platform_battery(root,c.platform,Core::Mgba,&c.stem,data)?;
    }
    Ok(())
}
fn transfer(s:&mut TcpStream,root:&Path,carts:&[Cart],out:Option<&Cart>)->io::Result<()> {
    match out {
        Some(c)=>{
            let data=crate::persist::read_sav(root,c.platform,&c.stem)?.ok_or_else(||invalid("No save for this game"))?;
            if data.is_empty()||data.len()>LIMIT{return Err(invalid("Unexpected save size"))}
            send(s,b"GET")?;send(s,key(c).as_bytes())?;send(s,&Sha256::digest(&data))?;send(s,&data)?;
            let ack=text(s)?;if ack!="OK"{return Err(invalid(&ack))}
        }
        None=>{
            send(s,b"PUT")?;let name=text(s)?;
            let mut matches=carts.iter().filter(|c| key(c)==name);
            let c=matches.next().ok_or_else(||invalid("Slot found no matching game on the same platform"))?;
            if matches.next().is_some(){return Err(invalid("Slot has multiple games with the same name"))}
            let hash=read(s,32)?;let data=read(s,LIMIT)?;
            if hash.as_slice()!=Sha256::digest(&data).as_slice(){return Err(invalid("Verification failed"))}
            import(root,c,&data)?;send(s,b"OK")?;
        }
    }
    Ok(())
}
pub(super) struct Host {
    listener:TcpListener, socket:Option<TcpStream>, result:Option<mpsc::Receiver<io::Result<()>>>,
    verified:bool, connected_at:std::time::Instant,
    pub address:String,pub status:String,pub carts:Vec<Cart>,pub outgoing:Vec<usize>,pub picking:bool,pub done:bool,
}
impl Host {
    pub fn new(root:&Path,mut carts:Vec<Cart>,address:Option<Ipv4Addr>)->io::Result<Self>{
        let ip = match address {
            Some(ip) => ip.into(),
            None => {
                let udp = UdpSocket::bind("0.0.0.0:0")?;
                udp.connect("192.0.2.1:9")?;
                udp.local_addr()?.ip()
            }
        };
        let listener=TcpListener::bind((ip,PORT))?;listener.set_nonblocking(true)?;
        carts.sort_by(|a,b| (slot_store::title_search::initial(&a.stem),&a.stem,&a.rom).cmp(&(slot_store::title_search::initial(&b.stem),&b.stem,&b.rom)));
        carts.dedup_by(|a,b| a.rom==b.rom && a.platform==b.platform);
        let outgoing=carts.iter().enumerate().filter(|(_,c)|{
            let dir=root.join("Saves").join(c.platform.dir_name());
            ["sav","srm"].iter().any(|ext|dir.join(format!("{}.{}",c.stem,ext)).is_file())
        }).map(|(i,_)|i).collect();
        Ok(Self{listener,socket:None,result:None,verified:false,connected_at:std::time::Instant::now(),address:ip.to_string(),status:"Enter this IP in the Android helper".into(),carts,outgoing,picking:false,done:false})
    }
    pub fn poll(&mut self){
        if self.socket.is_none() && !self.done {
            if let Ok((mut s,addr))=self.listener.accept(){
                if s.set_nonblocking(false).is_ok()
                    && s.set_write_timeout(Some(Duration::from_secs(1))).is_ok()
                    && send(&mut s,b"PEGASUS-SLOT-1").is_ok()
                    && s.set_nonblocking(true).is_ok()
                {self.status=format!("Connecting to {}",addr.ip());self.socket=Some(s);self.connected_at=std::time::Instant::now();}
            }
        }
        if self.result.is_none() && !self.done {
            if let Some(s)=self.socket.as_mut() {
                let mut hello=[0u8;18];
                let alive=match s.peek(&mut hello) {
                    Ok(0)=>false,
                    Ok(18) if !self.verified && hello==*b"\0\0\0\x0ePEGASUS-SLOT-1"=>{
                        self.verified=s.read_exact(&mut hello).is_ok();
                        if self.verified { self.status="Connected to SkyGarden helper".into(); }
                        self.verified
                    },
                    Ok(n)=>!self.verified && n<hello.len() && self.connected_at.elapsed()<Duration::from_secs(8),
                    Err(e) if e.kind()==io::ErrorKind::WouldBlock=>self.verified || self.connected_at.elapsed()<Duration::from_secs(8),
                    _=>false,
                };
                if !alive { self.socket=None;self.picking=false;self.verified=false;self.status="Reconnect in the Android helper".into(); }
            }
        }
        if let Some(rx)=&self.result {
            match rx.try_recv(){Ok(r)=>{self.status=match r{Ok(())=>"Save transfer complete".into(),Err(e)=>format!("Transfer failed: {e}")};self.result=None;self.done=true;},
                Err(mpsc::TryRecvError::Disconnected)=>{self.result=None;self.done=true;self.status="Connection ended".into();}, _=>{}}
        }
    }
    pub fn ready(&self)->bool{self.verified && self.result.is_none() && !self.done}
    pub fn start(&mut self,root:&Path,idx:Option<usize>)->io::Result<()>{
        let mut s=self.socket.as_ref().ok_or_else(||invalid("Not connected"))?.try_clone()?;
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(Duration::from_secs(300)))?;
        let carts=self.carts.clone();let root=root.to_owned();let(tx,rx)=mpsc::channel();
        std::thread::Builder::new().name("pegasus-save".into()).spawn(move||{
            let res=transfer(&mut s,&root,&carts,idx.map(|i|&carts[i]));
            if let Err(e)=&res{let _=send(&mut s,e.to_string().as_bytes());}
            let _=s.shutdown(Shutdown::Both);let _=tx.send(res);
        })?;
        self.picking=false;self.result=Some(rx);self.status=if idx.is_some(){"Sending save"}else{"Select a save in the Android helper"}.into();Ok(())
    }
}
impl Drop for Host {fn drop(&mut self){if let Some(s)=&self.socket{let _=s.shutdown(Shutdown::Both);}}}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(root: &Path, platform: Platform) -> Cart {
        for dir in ["System", "Config", "Games"] { fs::create_dir_all(root.join(dir)).unwrap(); }
        let rom = root.join("Games").join("Test Card");
        fs::write(&rom,b"fixture rom").unwrap();
        Cart { platform, stem: "Test Card".into(), rom, label: None, title: String::new(), code: String::new(), shell: None }
    }

    fn connected() -> (TcpStream,TcpStream) {
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let client=TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let server=listener.accept().unwrap().0;
        for socket in [&server,&client] { socket.set_read_timeout(Some(Duration::from_secs(8))).unwrap(); }
        (server,client)
    }

    #[cfg(windows)]
    #[test]
    fn desktop_host_pairs_on_the_selected_address() {
        let root = tempfile::tempdir().unwrap();
        let mut host = Host::new(root.path(), Vec::new(), Some(Ipv4Addr::LOCALHOST)).unwrap();
        let mut peer = TcpStream::connect((Ipv4Addr::LOCALHOST, PORT)).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        host.poll();
        assert_eq!(read(&mut peer, 32).unwrap(), b"PEGASUS-SLOT-1");
        assert!(!host.ready());
        send(&mut peer, b"PEGASUS-SLOT-1").unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while !host.ready() && std::time::Instant::now() < deadline {
            host.poll();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(host.ready(), "{}", host.status);
    }

    #[test]
    fn three_platforms_send_and_receive_battery_over_tcp() {
        for platform in [Platform::Gb, Platform::Gbc, Platform::Gba] {
            let folder=tempfile::tempdir().unwrap();
            let root=folder.path();
            let c=fixture(root,platform);
            let before=vec![5;8192]; let after=vec![9;8192];
            crate::persist::write_sav(root,platform,&c.stem,&before).unwrap();
            for outgoing in [true,false] {
                let (mut server,mut client)=connected();
                std::thread::scope(|scope| {
                    let task=scope.spawn(|| transfer(&mut server,root,std::slice::from_ref(&c),outgoing.then_some(&c)));
                    if outgoing {
                        assert_eq!(text(&mut client).unwrap(),"GET");
                        assert_eq!(text(&mut client).unwrap(),key(&c));
                        assert_eq!(read(&mut client,32).unwrap(),Sha256::digest(&before).to_vec());
                        assert_eq!(read(&mut client,LIMIT).unwrap(),before);
                        send(&mut client,b"OK").unwrap();
                    } else {
                        assert_eq!(text(&mut client).unwrap(),"PUT");
                        send(&mut client,key(&c).as_bytes()).unwrap();
                        send(&mut client,&Sha256::digest(&after)).unwrap();
                        send(&mut client,&after).unwrap();
                        assert_eq!(text(&mut client).unwrap(),"OK");
                    }
                    task.join().unwrap().unwrap();
                });
            }
            assert_eq!(crate::persist::read_sav(root,platform,&c.stem).unwrap().unwrap(),after);
        }
    }

    #[test]
    fn bad_digest_does_not_overwrite_slot_progress() {
        let folder=tempfile::tempdir().unwrap(); let root=folder.path();
        let c=fixture(root,Platform::Gbc);
        crate::persist::write_sav(root,c.platform,&c.stem,&[1;8192]).unwrap();
        let (mut server,mut client)=connected();
        send(&mut client,key(&c).as_bytes()).unwrap();
        send(&mut client,&[0;32]).unwrap();send(&mut client,&[2;8192]).unwrap();
        assert!(transfer(&mut server,root,std::slice::from_ref(&c),None).is_err());
        assert_eq!(crate::persist::read_sav(root,c.platform,&c.stem).unwrap().unwrap(),vec![1;8192]);
    }
}
