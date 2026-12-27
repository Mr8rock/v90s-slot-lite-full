mod common;
use std::{fs, sync::atomic::Ordering};
use slot::{app::Phase, card_log::CardWrites, persist, save_backup};
use slot_input::{Action,Btn};
use slot_store::{Platform,Core,StateRing};
const P:Platform=Platform::Gba; const C:Core=Core::Mgba;
fn key(a:&mut slot::app::App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn flush(r:&std::path::Path,n:u8){persist::flush(r,P,C,"Emerald",Some(&[n;32]),Some(&[n;16])).unwrap();}
fn backup(r:&std::path::Path,name:&str)->std::path::PathBuf {r.join("Backups/GBA/mgba/Emerald").join(name)}
#[test]
fn two_generations_roundtrip_and_unchanged_save_does_not_rotate(){
 let d=common::tmp_root_with_carts(&["Emerald"]);flush(d.path(),1);flush(d.path(),2);flush(d.path(),2);
 let prev=save_backup::previous(d.path(),P,C,"Emerald").unwrap().unwrap();assert_eq!(prev.state,Some(vec![1;32]));assert_eq!(prev.sav,Some(vec![1;16]));
 save_backup::restore(d.path(),P,C,"Emerald").unwrap();assert_eq!(persist::read_resume(d.path(),P,C,"Emerald").unwrap(),Some(vec![1;32]));assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![1;16]));assert!(backup(d.path(),"before-restore.bin").is_file());
 assert!(save_backup::previous(d.path(),Platform::Gb,C,"Emerald").unwrap().is_none());assert!(save_backup::previous(d.path(),P,Core::Gpsp,"Emerald").unwrap().is_none());
}
#[test]
fn corrupt_backup_is_rejected_before_touching_primary(){
 let d=common::tmp_root_with_carts(&["Emerald"]);flush(d.path(),1);flush(d.path(),2);
 let p=backup(d.path(),"previous.bin");let mut b=fs::read(&p).unwrap();b[27]^=1;fs::write(&p,b).unwrap();
 assert!(save_backup::restore(d.path(),P,C,"Emerald").is_err());assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![2;16]));
}
#[test]
fn partial_primary_failure_keeps_last_committed_generation_and_can_retry(){
 let d=common::tmp_root_with_carts(&["Emerald"]);flush(d.path(),1);
 let committed=fs::read(backup(d.path(),"current.bin")).unwrap();
 fs::remove_dir_all(d.path().join("Saves")).unwrap();fs::write(d.path().join("Saves"),b"blocked").unwrap();
 assert!(persist::flush(d.path(),P,C,"Emerald",Some(&[2;32]),Some(&[2;16])).is_err());
 assert_eq!(fs::read(backup(d.path(),"current.bin")).unwrap(),committed);
 assert_eq!(save_backup::previous(d.path(),P,C,"Emerald").unwrap().unwrap().state,Some(vec![1;32]));
 fs::remove_file(d.path().join("Saves")).unwrap();flush(d.path(),2);assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![2;16]));
}
#[test]
fn backup_write_failure_does_not_touch_primary(){
 let d=common::tmp_root_with_carts(&["Emerald"]);flush(d.path(),1);
 fs::create_dir(backup(d.path(),"previous.bin")).unwrap();
 assert!(persist::flush(d.path(),P,C,"Emerald",Some(&[2;32]),Some(&[2;16])).is_err());
 assert_eq!(persist::read_resume(d.path(),P,C,"Emerald").unwrap(),Some(vec![1;32]));
}
#[test]
fn missing_mount_does_not_create_save_directories(){
 let d=tempfile::tempdir().unwrap();let r=d.path().join("missing");
 assert!(persist::flush(&r,P,C,"Emerald",Some(&[1]),None).is_err());assert!(!r.exists());assert!(save_backup::probe(&r).is_err());assert!(!r.exists());
}
#[test]
fn settings_success_cannot_clear_failed_game_save(){
 let w=CardWrites::default();w.failed("autosave",&std::io::Error::other("removed card"));w.wrote("slot.state",&Ok(()));assert!(w.failing());
 w.wrote("retry",&Ok(()));w.progress_saved();assert!(!w.failing());
 w.failed("slot.state",&std::io::Error::other("config error"));w.wrote("autosave",&Ok(()));assert!(w.failing());
}
#[test]
fn successful_exit_shows_only_a_two_second_green_check_on_home(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=common::app_playing_in(d.path(),"Emerald");
 assert!(!a.save_check_visible());a.apply(Action::Eject);assert!(!a.save_check_visible());
 for _ in 0..300 {a.update(1.0/60.0);if matches!(a.phase(),Phase::Shelf){break;}}
 assert!(matches!(a.phase(),Phase::Shelf));let start=a.now();assert!(a.save_check_visible());
 let mut draw=Vec::new();a.draw(&mut draw);assert_eq!(draw.iter().filter(|d|matches!(d,slot_ui::Draw::Rect{colour,..} if *colour==[0.15,0.9,0.3,1.])).count(),7);
 a.tick_ms(start+1_999);assert!(a.save_check_visible());a.tick_ms(start+2_000);assert!(!a.save_check_visible());
}
#[test]
fn failed_exit_keeps_core_and_retry_recovers_then_exit_gets_check(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=common::app_playing_in(d.path(),"Emerald");
 let states=d.path().join("States");fs::remove_dir_all(&states).unwrap();fs::write(&states,b"blocked").unwrap();
 a.apply(Action::Eject);assert!(matches!(a.phase(),Phase::Playing{..}));assert!(a.card_alarm());assert!(!a.save_check_visible());assert_eq!(a.utility_text().unwrap().0,"存储卡与存档");
 fs::remove_file(&states).unwrap();key(&mut a,Btn::A);assert!(!a.card_alarm());assert!(matches!(a.phase(),Phase::Playing{..}));assert!(!a.save_check_visible());
 a.apply(Action::Eject);for _ in 0..300{a.update(1.0/60.0);if matches!(a.phase(),Phase::Shelf){break;}}
 assert!(a.save_check_visible());assert_eq!(StateRing::new(d.path(),P,C,"Emerald").read_resume().unwrap(),Some(vec![9;1024]));
}
#[test]
fn readonly_failure_never_gets_check_and_retry_does_not_clear_it(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let (mut a,ro)=common::app_playing_with_card(d.path(),"Emerald");
 ro.store(true,Ordering::Relaxed);a.apply(Action::Eject);assert!(matches!(a.phase(),Phase::Playing{..}));assert!(!a.save_check_visible());key(&mut a,Btn::A);assert!(a.card_alarm());
 ro.store(false,Ordering::Relaxed);key(&mut a,Btn::A);assert!(!a.card_alarm());assert!(!a.save_check_visible());
}
#[test]
fn restore_is_confirmed_on_home_and_blocked_while_game_running(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);flush(d.path(),1);flush(d.path(),2);
 let mut a=common::boot(d.path());a.apply(Action::QuickMenu);for _ in 0..12{if a.quick_menu()==Some(slot_ui::QuickRow::SaveRecovery){break;}key(&mut a,Btn::Down);}key(&mut a,Btn::A);key(&mut a,Btn::Down);key(&mut a,Btn::A);
 assert_eq!(a.utility_text().unwrap().0,"恢复上一份备份？");assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![2;16]));
 key(&mut a,Btn::Down);key(&mut a,Btn::A);assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![1;16]));
 let mut a=common::app_playing_in(d.path(),"Emerald");a.apply(Action::QuickMenu);for _ in 0..slot_ui::QuickRow::PLAY.len(){if a.in_game_menu()==Some(slot_ui::QuickRow::PlaySaveRecovery){break;}key(&mut a,Btn::Down);}key(&mut a,Btn::A);key(&mut a,Btn::Down);key(&mut a,Btn::A);
 assert_eq!(a.utility_text().unwrap().0,"存储卡与存档");assert!(a.utility_footer().unwrap().contains("返回主页"));
}


#[test]
fn untrusted_core_cannot_clear_an_existing_save_error_or_show_success_check() {
 struct Untrusted;
 impl persist::Snapshot for Untrusted {
  fn state(&self)->Option<Vec<u8>>{Some(vec![0;32])}
  fn save_ram(&self)->Option<Vec<u8>>{Some(vec![0;16])}
  fn thumb(&self)->Option<Vec<u8>>{None}
  fn load(&self,_:Vec<u8>){}
  fn resume_trusted(&self)->bool{false}
  fn save_ram_trusted(&self)->bool{false}
 }
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=common::app_playing_in(d.path(),"Emerald");
 let states=d.path().join("States");fs::remove_dir_all(&states).unwrap();fs::write(&states,b"blocked").unwrap();
 a.apply(Action::Eject);assert!(a.card_alarm());fs::remove_file(&states).unwrap();a.set_snapshot(Box::new(Untrusted));
 a.flush_resume();a.tick_ms(a.now()+1);assert!(a.card_alarm());key(&mut a,Btn::A);assert!(a.card_alarm());
 assert!(!a.save_check_visible());assert!(persist::read_resume(d.path(),P,C,"Emerald").unwrap().is_none());
}
#[test]
fn repeated_restore_keeps_the_before_restore_protection_copy() {
 let d=common::tmp_root_with_carts(&["Emerald"]);flush(d.path(),1);flush(d.path(),2);
 save_backup::restore(d.path(),P,C,"Emerald").unwrap();let before=fs::read(backup(d.path(),"before-restore.bin")).unwrap();
 save_backup::restore(d.path(),P,C,"Emerald").unwrap();assert_eq!(fs::read(backup(d.path(),"before-restore.bin")).unwrap(),before);
}

#[test]
fn an_unresponsive_core_can_exit_without_overwriting_progress_or_claiming_a_save(){
 struct Empty;
 impl persist::Snapshot for Empty {
  fn state(&self)->Option<Vec<u8>>{None}
  fn save_ram(&self)->Option<Vec<u8>>{None}
  fn thumb(&self)->Option<Vec<u8>>{None}
  fn load(&self,_:Vec<u8>){}
 }
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);flush(d.path(),1);flush(d.path(),2);
 let committed=fs::read(backup(d.path(),"current.bin")).unwrap();
 let mut a=common::app_playing_in(d.path(),"Emerald");a.set_snapshot(Box::new(Empty));
 a.apply(Action::Eject);
 for _ in 0..300 {a.update(1.0/60.0);if matches!(a.phase(),Phase::Shelf){break;}}
 assert!(matches!(a.phase(),Phase::Shelf));assert!(!a.save_check_visible());
 assert_eq!(persist::read_resume(d.path(),P,C,"Emerald").unwrap(),Some(vec![2;32]));
 assert_eq!(persist::read_sav(d.path(),P,"Emerald").unwrap(),Some(vec![2;16]));
 assert_eq!(fs::read(backup(d.path(),"current.bin")).unwrap(),committed);
 assert!(slot_store::read_slot_state(d.path()).cart.is_none());
}
