#[test]
#[ignore="needs test ROM and desktop core"]
fn console_roundtrip() {
    use slot_retro::{LibretroCore,RetroCore,ButtonMask};
    let d=std::path::PathBuf::from(std::env::var("SLOT_QA").unwrap());
    for (core,ext) in [("fceumm","nes"),("snes9x","sfc")] {
        let mut emu=LibretroCore::open(&d.join(format!("{core}_libretro.dll"))).unwrap();
        let card = tempfile::tempdir().unwrap();
        let platform = if ext == "nes" { "FC" } else { "SFC" };
        let folder = card.path().join("Games").join(platform);
        std::fs::create_dir_all(&folder).unwrap();
        let archive = folder.join("测试游戏.zip");
        std::fs::copy(d.join(format!("qa/test-{ext}.zip")), &archive).unwrap();
        emu.load(&archive).unwrap();
        for _ in 0..120 {emu.run_frame(ButtonMask(0));}
        let (w,h)=emu.video_dimensions(); println!("{core}: native {w}x{h}"); assert!(w>=256 && h>=224); assert_eq!(emu.video_xrgb8888().len(),(w*h*4) as usize);
        assert!(emu.video_xrgb8888().chunks_exact(4).any(|p|p[..3].iter().max()!=p[..3].iter().min()),"{core} picture");
        assert!(!emu.take_audio().is_empty(),"{core} audio");
        let ram=emu.save_ram().expect("battery");assert_eq!(ram[0],0x55,"{core} battery");
        emu.load_save_ram(&ram).unwrap();let st=emu.serialize().unwrap();emu.unserialize(&st).unwrap();
        println!("{core}: rendered, audio, SRAM and state OK");
    }
}
