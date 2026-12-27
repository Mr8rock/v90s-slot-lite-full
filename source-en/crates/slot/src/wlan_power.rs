use std::sync::atomic::{AtomicU64,Ordering};
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Use { Transfer=1, Link=2 }
#[derive(Default)]
struct Owner { next:AtomicU64, current:AtomicU64 }
impl Owner{
    fn claim(&self,kind:Use)->u64 {
        let id=(self.next.fetch_add(1,Ordering::SeqCst)+1)*4+kind as u64;
        self.current.store(id,Ordering::SeqCst);id
    }
    fn end(&self,id:u64)->bool {
        id!=0 && self.current.compare_exchange(id,0,Ordering::SeqCst,Ordering::SeqCst).is_ok()
    }
}
static OWNER:Owner=Owner{next:AtomicU64::new(0),current:AtomicU64::new(0)};
pub fn claim(kind:Use)->u64 { OWNER.claim(kind) }
pub fn is_current(id:u64)->bool{OWNER.current.load(Ordering::SeqCst)==id}
pub fn release(id:u64){if OWNER.end(id){notify_idle();}}
pub fn release_link(){
    let id=OWNER.current.load(Ordering::SeqCst);
    if id%4==Use::Link as u64{release(id);}
}
pub fn sleep(){OWNER.current.store(0,Ordering::SeqCst);notify_idle();}
#[cfg(not(feature="device"))]
fn notify_idle(){}
#[cfg(feature="device")]
pub use device::boot;
#[cfg(target_os="linux")]
pub(crate) use device::{lock,enable};
#[cfg(feature="device")]
fn notify_idle(){device::notify();}
#[cfg(target_os="linux")]
mod device{
    use super::*;
    use std::{path::{Path,PathBuf},process::{Command,Stdio},sync::{Mutex,MutexGuard,OnceLock,mpsc::{self,SyncSender}},thread,time::{Instant,Duration}};
    static HARDWARE:Mutex<()>=Mutex::new(());
    static SIGNAL:OnceLock<SyncSender<()>>=OnceLock::new();
    pub fn lock()->MutexGuard<'static,()>{HARDWARE.lock().unwrap_or_else(|e|e.into_inner())}
    fn script(root:&Path, action:&str)->Command{
        let mut cmd=Command::new("/bin/sh");cmd.arg(root.join("System/radio-power.sh")).arg(action);cmd
    }
    // Caller holds HARDWARE through initialisation, so an older close cannot
    // tear down the next user's connection.
    pub fn enable(root:&Path,id:u64)->std::io::Result<()>{
        if !is_current(id){return Err(std::io::Error::other("Network cancelled"));}
        let mut cmd=script(root,"on");
        use std::os::unix::process::CommandExt;
        let mut child=cmd.process_group(0).stdin(Stdio::null()).spawn()?;
        loop{
            if !is_current(id){
                unsafe{libc::kill(-(child.id() as i32),libc::SIGTERM);}
                let _=child.wait();return Err(std::io::Error::other("Network cancelled"));
            }
            if let Some(s)=child.try_wait()?{return if s.success(){Ok(())}else{Err(std::io::Error::other("Cannot enable wireless adapter"))};}
            thread::sleep(Duration::from_millis(50));
        }
    }
    pub fn notify(){if let Some(tx)=SIGNAL.get(){let _=tx.try_send(());}}
    pub fn boot(root:PathBuf){
        let (tx,rx)=mpsc::sync_channel(1);if SIGNAL.set(tx).is_err(){return;}
        thread::spawn(move||{
            // BaseOS rcS can load/unblock the module after Slot's first frame.
            let boot_window=Instant::now()+Duration::from_secs(75);
            let mut force=true;
            loop{
                if is_current(0) && (force || Path::new("/sys/module/8821cs").exists()){
                    let _lock=lock();
                    if is_current(0){if !script(&root,"off").status().is_ok_and(|s|s.success()){eprintln!("slot: could not switch WLAN off");}}
                }
                if Instant::now()<boot_window{
                    force=rx.recv_timeout(Duration::from_secs(2)).is_ok();
                }else{
                    if rx.recv().is_err(){return;}force=true;
                }
            }
        });
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn stale_release_cannot_interrupt_the_next_session(){
        let owner=Owner::default();
        let museum=owner.claim(Use::Transfer);let link=owner.claim(Use::Link);
        assert!(!owner.end(museum));assert_eq!(owner.current.load(Ordering::SeqCst),link);
        assert!(owner.end(link));assert_eq!(owner.current.load(Ordering::SeqCst),0);
    }
}
