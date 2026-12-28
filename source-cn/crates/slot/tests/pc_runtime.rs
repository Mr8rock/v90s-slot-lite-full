#![cfg(windows)]
use std::path::PathBuf;
use slot_retro::{LibretroCore, RetroCore, ButtonMask};

#[test]
#[ignore = "Requires SLOT_PC_CORE and SLOT_PC_ROM_GBA/GB/GBC"]
fn bundled_windows_mgba_loads_and_runs_all_three_platforms() {
    let library=PathBuf::from(std::env::var_os("SLOT_PC_CORE").unwrap());
    let tmp=tempfile::tempdir().unwrap();
    for platform in ["GBA","GB","GBC"] {
        let rom=PathBuf::from(std::env::var_os(format!("SLOT_PC_ROM_{platform}")).unwrap());
        let mut core=LibretroCore::open_with(&library,tmp.path(),tmp.path()).expect("bundled mGBA DLL opens");
        core.load(&rom).expect("real supplied game loads");
        for frame in 0..1200 {
            core.run_frame(ButtonMask(if frame%120<10 {ButtonMask::START}else{0}));
            let _=core.take_audio();
            let pixels=core.video_xrgb8888();
            if frame>=180 && pixels.chunks_exact(4).any(|p| p[..3]!=pixels[..3]) {break;}
        }
        let pixels=core.video_xrgb8888();
        assert_eq!(pixels.len(),240*160*4);
        assert!(pixels.chunks_exact(4).any(|p| p[..3]!=pixels[..3]),"{platform} must produce a picture");
        let state=core.serialize().unwrap();assert!(!state.is_empty());
        core.unserialize(&state).unwrap();
        println!("PASS Windows mGBA: {platform}, picture and state roundtrip");
    }
}
