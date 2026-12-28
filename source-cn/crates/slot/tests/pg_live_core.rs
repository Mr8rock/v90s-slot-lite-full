#![cfg(windows)]
mod common;
use slot::{session::Session,app::Phase};
use slot_input::Action;
use slot_store::{SlotState,Shader,GbPalette,Platform,write_slot_state};
fn saturation(f:&[u8])->f64 {
    f.chunks_exact(4).map(|p| (*p[..3].iter().max().unwrap()-*p[..3].iter().min().unwrap()) as f64).sum::<f64>()/(f.len()/4) as f64
}
fn wait(stage:&str,s:&mut Session,now:&mut u64,cond:impl Fn(&[u8])->bool) {
    let deadline=std::time::Instant::now()+std::time::Duration::from_secs(12);let mut last=-1.0;
    loop {
        if matches!(s.app().phase(),Phase::Playing{..}) {
            if let Some(frame)=s.frame() {last=saturation(&frame);if cond(&frame) {return;}}
        }
        assert!(std::time::Instant::now()<deadline,"{stage}: saturation={last}, frames={}",s.frames_published());
        *now+=17;s.feed([],*now);s.update(1.0/60.0);std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[test]
#[ignore="Requires SLOT_PC_CORE and SLOT_PC_ROM_GB"]
fn enabling_pg_during_a_real_game_makes_input_greyscale_and_disabling_restores_it() {
    let d=common::tmp_root_with_gb_carts(&["Tetris"]);
    std::fs::copy(std::env::var("SLOT_PC_CORE").unwrap(),d.path().join("System/mgba_libretro.dll")).unwrap();
    std::fs::copy(std::env::var("SLOT_PC_ROM_GB").unwrap(),d.path().join("Games/GB/Tetris.gb")).unwrap();
    let original=GbPalette::parse("SGB 4-H").unwrap();
    write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(Platform::Gb),
        gb_palettes:true,gb_palette:original,shader_gb:Shader::FourPass,..Default::default()}).unwrap();
    let mut s=Session::boot_with(d.path().to_path_buf(),Box::new(slot::audio::StubSink::draining()));let mut now=0;
    wait("initial colour",&mut s,&mut now,|f|saturation(f)>6.0);
    // RGB565 expansion gives nominal grey slightly different 5/6-bit RGB values.
    s.app_mut().apply(Action::ShaderNext);
    wait("enable grayscale",&mut s,&mut now,|f|saturation(f)<4.0);
    assert_eq!(s.app().screen_shader(),Shader::PgMono);
    s.app_mut().apply(Action::ShaderNext);assert_eq!(s.app().screen_shader(),Shader::PgGreen);
    s.app_mut().apply(Action::ShaderNext);
    wait("restore colour",&mut s,&mut now,|f|saturation(f)>6.0);
    assert_eq!(s.app().screen_shader(),Shader::Off);assert_eq!(s.app().gb_palette(),Some(original));
}
