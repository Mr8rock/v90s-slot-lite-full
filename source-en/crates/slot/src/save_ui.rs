use super::*;
use std::io;

impl App {
    pub fn save_check_visible(&self)->bool {
        matches!(self.phase,Phase::Shelf) && self.navigation_visible() && self.utility.is_none()
            && !self.card_alarm() && self.save_check_until.is_some_and(|until|self.now()<until)
    }
    fn writable_card(&mut self)->io::Result<()> {
        self.card_read_only=self.power.as_ref().is_some_and(|p|p.card_read_only());
        if self.card_read_only {return Err(io::Error::new(io::ErrorKind::PermissionDenied,"card is read-only"));}
        crate::save_backup::probe(self.root().ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"no card"))?)
    }
    fn retry_progress(&mut self)->io::Result<()> {
        self.settle_saves();self.writable_card()?;
        let root=self.root().unwrap();
        let stem=self.seated().ok_or_else(||io::Error::other("no running game"))?;
        let snapshot=self.snapshot.as_ref().ok_or_else(||io::Error::other("no core snapshot"))?;
        let bytes=snapshot.state().ok_or_else(||io::Error::other("core returned no state"))?;
        let (state,sav)=trusted_write(snapshot.as_ref(),bytes,"retry");
        if state.is_none()&&sav.is_none() {return Err(io::Error::other("core progress is not trusted"));}
        persist::flush(root,self.platform,self.core,stem,state.as_deref(),sav.as_deref())?;
        let config=write_slot_state(root,&self.state);self.card_writes.wrote("slot.state",&config);config?;self.card_writes.progress_saved();Ok(())
    }
    fn restore_target(&self)->Option<(Platform,Core,String)> {
        if self.seated().is_some(){return None;}
        let cart=self.shelf().carts.get(self.shelf().index)?;
        let core=slot_store::core_for_platform(self.root()?,&cart.stem,cart.platform);
        Some((cart.platform,core,cart.stem.clone()))
    }
    pub(super) fn recovery_text(&self,kind:u8,index:usize)->(String,Vec<String>,usize) {
        if kind==14 {
            return ("Restore previous backup?".into(),vec!["Cancel".into(),"Confirm restoring the save for the selected game".into()],index);
        }
        let status=if self.card_read_only {"Read-only; power off and check the card on a PC"}
            else if self.card_writes.failing(){"Write failed; check memory card and retry"}else{"No write errors found"};
        ("Memory Card & Saves".into(),vec!["Recheck and retry saving".into(),"Restore previous backup for selected game".into(),
            format!("Status: {status}"),"Removing the card or resetting loses unsaved in-memory progress".into()],index)
    }
    pub(super) fn recovery_input(&mut self,kind:u8,index:usize,action:Action) {
        if action==Action::Eject && matches!(self.phase,Phase::Playing{..}) {self.utility=None;self.eject();return;}
        if matches!(action,Action::GbaDown(Btn::B)|Action::QuickMenu) {
            self.save_notice=None;
            if kind==14 {self.utility=Some((13,1));}else{self.utility=None;}
            return;
        }
        let count=if kind==14 {2}else{4};
        match action {
            Action::GbaDown(Btn::Up)=>self.utility=Some((kind,(index+count-1)%count)),
            Action::GbaDown(Btn::Down)=>self.utility=Some((kind,(index+1)%count)),
            Action::GbaDown(Btn::A)=>{
                if kind==14 {
                    self.utility=Some((13,1));
                    if index==0 {return;}
                    self.settle_saves();
                    let result=self.writable_card().and_then(|_|{
                        let (p,c,stem)=self.restore_target().ok_or_else(||io::Error::other("no selected game"))?;
                        crate::save_backup::restore(self.root().unwrap(),p,c,&stem)
                    });
                    self.card_writes.wrote("restore",&result);
                    self.save_notice=Some(if result.is_ok(){"Backup restored; loads next time you enter the game".into()}else{"Restore failed; no valid backup or card not writable".into()});
                }else if index==0 {
                    if self.seated().is_none() {
                        let result=self.writable_card();
                        self.save_notice=Some(if result.is_ok(){"Check passed; enter game and retry saving"}else{"Check failed; power off and inspect card on PC"}.into());
                    }else {
                        let result=self.retry_progress();self.card_writes.wrote("retry",&result);
                        self.save_notice=if let Err(e)=result {eprintln!("slot: retry: {e}");Some("Retry failed; progress in memory, check card".into())}else{None};
                    }
                }else if index==1 {
                    if let Some((p,c,stem))=self.restore_target() {
                        match crate::save_backup::previous(self.root().unwrap(),p,c,&stem) {
                            Ok(Some(_))=>{self.save_notice=None;self.utility=Some((14,0));},
                            _=>self.save_notice=Some("No valid previous backup for this game and core".into())
                        }
                    }else {self.save_notice=Some("Return to shelf, select a game, then restore backup".into());}
                }
                let failing=self.card_read_only||self.card_writes.failing();
                if failing!=self.hud.alarmed(){self.log_card(failing);}
                self.hud.set_alarm(failing,self.now());
            },_=>{}
        }
    }
}
