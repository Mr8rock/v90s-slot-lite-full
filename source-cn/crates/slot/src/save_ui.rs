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
            return ("恢复上一份备份？".into(),vec!["取消".into(),"确认恢复所选游戏的存档".into()],index);
        }
        let status=if self.card_read_only {"只读，请关机后在电脑检查存储卡"}
            else if self.card_writes.failing(){"写入失败，请检查存储卡后重试"}else{"未发现写入错误"};
        ("存储卡与存档".into(),vec!["重新检测并重试保存".into(),"恢复所选游戏上一份备份".into(),
            format!("状态：{status}"),"拔卡或重置后，未写入的内存进度无法找回".into()],index)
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
                    self.save_notice=Some(if result.is_ok(){"已恢复备份，下次进入游戏时载入".into()}else{"恢复失败，未找到有效备份或存储卡不可写".into()});
                }else if index==0 {
                    if self.seated().is_none() {
                        let result=self.writable_card();
                        self.save_notice=Some(if result.is_ok(){"检测通过；请进入游戏后重试保存"}else{"检测失败，请关机后在电脑检查存储卡"}.into());
                    }else {
                        let result=self.retry_progress();self.card_writes.wrote("retry",&result);
                        self.save_notice=if let Err(e)=result {eprintln!("slot: retry: {e}");Some("重试失败，进度仍在内存中，请检查存储卡".into())}else{None};
                    }
                }else if index==1 {
                    if let Some((p,c,stem))=self.restore_target() {
                        match crate::save_backup::previous(self.root().unwrap(),p,c,&stem) {
                            Ok(Some(_))=>{self.save_notice=None;self.utility=Some((14,0));},
                            _=>self.save_notice=Some("此游戏和核心暂无有效的上一份备份".into())
                        }
                    }else {self.save_notice=Some("请先返回主页，选中游戏后恢复备份".into());}
                }
                let failing=self.card_read_only||self.card_writes.failing();
                if failing!=self.hud.alarmed(){self.log_card(failing);}
                self.hud.set_alarm(failing,self.now());
            },_=>{}
        }
    }
}
