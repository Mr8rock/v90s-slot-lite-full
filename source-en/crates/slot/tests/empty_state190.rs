#![cfg(windows)]
use slot_retro::{LibretroCore,RetroCore,ButtonMask};
#[test]
#[ignore="Requires SLOT_PC_CORE and SLOT_PC_ROM_GBA"]
fn empty_state_is_refused_and_the_real_core_keeps_running(){
 let d=tempfile::tempdir().unwrap();
 let mut c=LibretroCore::open_with(std::path::Path::new(&std::env::var("SLOT_PC_CORE").unwrap()),d.path(),d.path()).unwrap();
 c.load(std::path::Path::new(&std::env::var("SLOT_PC_ROM_GBA").unwrap())).unwrap();
 assert!(c.unserialize(&[]).is_err());
 for _ in 0..60 {c.run_frame(ButtonMask(0));let _=c.take_audio();}
 assert!(!c.video_xrgb8888().is_empty());
}
