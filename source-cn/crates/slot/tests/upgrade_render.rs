#![cfg(windows)]
mod common;
use std::ffi::{c_void,CString};
use libloading::Library;
use slot_gfx::{Surface,GfxError,Compositor,OUT_W,OUT_H};
use slot::frontend::Frontend;
use slot_input::{Btn,InputSource,Millis,RawEvent};
use slot_store::{SlotState,write_slot_state,Appearance};
use slot_ui::QuickRow;
struct Angle { egl: Library, gles: Library }
impl Surface for Angle {
    fn make_current(&mut self)->Result<(),GfxError>{Ok(())}
    fn window_size(&self)->(u32,u32){(OUT_W,OUT_H)}
    fn swap(&mut self)->Result<(),GfxError>{Ok(())}
    fn proc_address(&self,name:&str)->*const c_void {
        unsafe {
            if let Ok(f)=self.gles.get::<unsafe extern "system" fn()>(name.as_bytes()){return *f as *const c_void;}
            let get=self.egl.get::<unsafe extern "system" fn(*const i8)->*const c_void>(b"eglGetProcAddress").unwrap();
            get(CString::new(name).unwrap().as_ptr())
        }
    }
}
fn png(path:&str,w:u32,h:u32,pixels:&[u8]){
    let f=std::fs::File::create(path).unwrap(); let mut e=png::Encoder::new(f,w,h);
    e.set_color(png::ColorType::Rgba);e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(pixels).unwrap();
}

struct Input(Vec<RawEvent>);
impl InputSource for Input {fn poll(&mut self,_:Millis)->Vec<RawEvent>{std::mem::take(&mut self.0)}}
fn step(f:&mut Frontend,input:Vec<RawEvent>,now:&mut u64) { *now+=17;f.advance_at(&mut Input(input),*now,0.017); }
fn tap(f:&mut Frontend,b:Btn,now:&mut u64) {step(f,vec![RawEvent::Down(b)],now);step(f,vec![RawEvent::Up(b)],now);}
fn settle(f:&mut Frontend,c:&mut Compositor,now:&mut u64,panel:(u32,u32)) {for _ in 0..240 {step(f,vec![],now);f.render(c,panel);std::thread::sleep(std::time::Duration::from_millis(2));}}
fn capture(f:&mut Frontend,c:&mut Compositor,panel:(u32,u32),name:&str,now:&mut u64) {for _ in 0..30 {step(f,vec![],now);}f.render(c,panel);let(w,h)=c.frame_size();let px=c.read_frame();assert_eq!(px.len(),(w*h*4) as usize);let dir=std::env::var("SLOT_QA_OUTPUT").unwrap();png(&format!("{dir}/{name}.png"),w,h,&px);}
fn go(f:&mut Frontend,row:QuickRow,now:&mut u64) {for _ in 0..16 {if f.app().quick_menu()==Some(row) || f.app().in_game_menu()==Some(row){return;}tap(f,Btn::Down,now);}panic!("missing row {row:?}");}
#[test]
#[ignore = "Requires SLOT_TEST_ANGLE, SLOT_QA_LABELS and SLOT_QA_OUTPUT; see README-ZH-CN.md"]
fn actual_frontend_and_gles_render_dark_light_menus_and_retained_features() {unsafe {
    let dark=slot_ui::core_button_legends_coloured(slot_ui::footer_ink(false));
    let light=slot_ui::core_button_legends_coloured(slot_ui::footer_ink(true));
    for (a,b) in dark.iter().zip(&light) {assert_eq!((a.w,a.h,&a.rgba),(b.w,b.h,&b.rgba),"both themes must use identical white keys, text and black halo");}
    let a = create_angle();
    let mut c=Compositor::new(&a).expect("compile actual GLES shaders and create FBOs");
    let get_error:unsafe extern "system" fn()->u32=std::mem::transmute(a.proc_address("glGetError"));
    let mut pixels=vec![0;(slot_gfx::SRC_W*slot_gfx::SRC_H*4) as usize];
    for (i,p) in pixels.chunks_mut(4).enumerate() {p.copy_from_slice(&[(i%255) as u8,100,180,255]);}
    c.upload_game(&pixels);c.set_screen_power(1.0);
    let mut frames=Vec::new();
    for effect in [slot_gfx::ScreenEffect::None,slot_gfx::ScreenEffect::FourPass,slot_gfx::ScreenEffect::None] {
        c.set_screen_effect(effect);c.begin_frame();c.draw_game();frames.push(c.read_frame());
        assert_eq!(get_error(),0);
    }
    assert_ne!(frames[0],frames[1]);assert_eq!(frames[0],frames[2]);
    assert!(c.take_shader_error().is_none());
    // Removing host metadata must preserve the original RetroArch shader image.
    std::env::set_var("SLOT_TEST_FOUR_PASS_UPSTREAM","1");
    let mut original=Compositor::new(&a).unwrap();original.upload_game(&pixels);original.set_screen_power(1.0);
    original.set_screen_effect(slot_gfx::ScreenEffect::FourPass);original.begin_frame();original.draw_game();
    let reference=original.read_frame();assert!(original.take_shader_error().is_none());
    std::env::remove_var("SLOT_TEST_FOUR_PASS_UPSTREAM");
    let mean=reference.iter().zip(&frames[1]).map(|(a,b)|a.abs_diff(*b) as f64).sum::<f64>()/reference.len() as f64;
    assert_eq!(reference,frames[1],"metadata removal must preserve reference pixels, mean error {mean}");
    println!("sanitized vs original four-pass mean channel error: {mean}");
    let output=std::env::var("SLOT_QA_OUTPUT").unwrap();let(w,h)=c.frame_size();
    png(&format!("{output}/four-pass-off.png"),w,h,&frames[0]);
    png(&format!("{output}/four-pass-fixed.png"),w,h,&frames[1]);
    // Failure is visible through the frontend notification, rather than just a log.
    std::env::set_var("SLOT_TEST_FOUR_PASS_ERROR","1");
    let mut failed=Compositor::new(&a).unwrap();failed.upload_game(&pixels);failed.set_screen_power(1.0);
    failed.set_screen_effect(slot_gfx::ScreenEffect::FourPass);failed.begin_frame();failed.draw_game();
    assert_eq!(failed.read_frame(),frames[0]);assert!(failed.take_shader_error().unwrap().contains("injected"));
    failed.draw_game();assert!(failed.take_shader_error().is_none(),"do not repeat failure each frame");
    std::env::remove_var("SLOT_TEST_FOUR_PASS_ERROR");assert_eq!(get_error(),0);

 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);
 for (old,new) in [("Emerald","口袋妖怪 绿宝石"),("Fusion","银河战士1 融合")] {std::fs::rename(d.path().join(format!("Games/GBA/{old}.gba")),d.path().join(format!("Games/GBA/{new}.gba"))).unwrap();}
 if let Ok(labels)=std::env::var("SLOT_QA_LABELS") {for (name,original) in [("口袋妖怪 绿宝石","口袋妖怪 绿宝石"),("银河战士1 融合","银河战士1 融合")] {let p=std::path::Path::new(&labels).join(format!("{original}.png"));std::fs::copy(p,d.path().join("Labels/GBA").join(format!("{name}.png"))).unwrap();}}
 let mut now=0;
 for (suffix,appearance) in [("dark",Appearance::Dark),("light",Appearance::Light)] {
  write_slot_state(d.path(),&SlotState{clock_set:true,show_titles:true,appearance,..Default::default()}).unwrap();
  
  let mut f=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(d.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
  f.upload_faces(&mut c);
  for panel in [(720,480),(640,480)] {let tag=format!("{suffix}-{}",panel.0);settle(&mut f,&mut c,&mut now,panel);capture(&mut f,&mut c,panel,&format!("shelf-{tag}"),&mut now);}
  tap(&mut f,Btn::Start,&mut now);capture(&mut f,&mut c,(640,480),&format!("core-picker-{suffix}"),&mut now);tap(&mut f,Btn::B,&mut now);for _ in 0..40 {step(&mut f,vec![],&mut now);}
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::Controls,&mut now);tap(&mut f,Btn::A,&mut now);
  capture(&mut f,&mut c,(640,480),&format!("controls-root-{suffix}"),&mut now);
  for (row,name) in [(QuickRow::ControlsShelf,"shelf-keys"),(QuickRow::Shortcuts,"shortcuts"),(QuickRow::ControlsInGame,"game-keys")] {
   go(&mut f,row,&mut now);tap(&mut f,Btn::A,&mut now);
   capture(&mut f,&mut c,(640,480),&format!("{name}-{suffix}"),&mut now);
   tap(&mut f,Btn::B,&mut now);
  }
  tap(&mut f,Btn::B,&mut now);go(&mut f,QuickRow::General,&mut now);tap(&mut f,Btn::A,&mut now);go(&mut f,QuickRow::LidOff,&mut now);
  capture(&mut f,&mut c,(640,480),&format!("settings-{suffix}"),&mut now);
  tap(&mut f,Btn::B,&mut now);tap(&mut f,Btn::B,&mut now);tap(&mut f,Btn::X,&mut now);
  capture(&mut f,&mut c,(640,480),&format!("picker-{suffix}"),&mut now);

 }

 // Actual running mGBA, real hold-M gesture, completed exit, and green check.
 {
  let root=common::tmp_root_with_carts(&["Emerald","Fusion"]);
  let rom=std::env::var("SLOT_PC_ROM_GBA").unwrap();
  for name in ["Emerald","Fusion"] {std::fs::copy(&rom,root.path().join(format!("Games/GBA/{name}.gba"))).unwrap();}
  std::fs::copy(std::env::var("SLOT_PC_CORE").unwrap(),root.path().join("System/mgba_libretro.dll")).unwrap();
  write_slot_state(root.path(),&SlotState{clock_set:true,..Default::default()}).unwrap();
  let mut f=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(root.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
  f.upload_faces(&mut c);settle(&mut f,&mut c,&mut now,(640,480));
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::SaveRecovery,&mut now);tap(&mut f,Btn::A,&mut now);
  capture(&mut f,&mut c,(640,480),"save-recovery-home",&mut now);
  tap(&mut f,Btn::B,&mut now);tap(&mut f,Btn::B,&mut now);tap(&mut f,Btn::A,&mut now);
  settle(&mut f,&mut c,&mut now,(640,480));assert!(matches!(f.app().phase(),slot::app::Phase::Playing{..}));
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::Settings,&mut now);tap(&mut f,Btn::A,&mut now);tap(&mut f,Btn::A,&mut now);
  go(&mut f,QuickRow::ColourCorrection,&mut now);tap(&mut f,Btn::Right,&mut now);assert!(f.app().colour_correction_for(slot_store::Platform::Gba));
  go(&mut f,QuickRow::Shader,&mut now);
  for _ in 0..5 {if f.app().screen_shader()==slot_store::Shader::Reflective{break;}tap(&mut f,Btn::Right,&mut now);}
  assert_eq!(f.app().screen_shader(),slot_store::Shader::Reflective);assert!(!f.app().colour_correction_for(slot_store::Platform::Gba));
  assert!(f.app().in_game_hidden().contains(&QuickRow::ColourCorrection));
  capture(&mut f,&mut c,(640,480),"reflective-ingame-menu",&mut now);
  tap(&mut f,Btn::Left,&mut now);assert!(!f.app().in_game_hidden().contains(&QuickRow::ColourCorrection));
  capture(&mut f,&mut c,(640,480),"correction-restored-ingame",&mut now);
  tap(&mut f,Btn::Menu,&mut now);
  // Capture through the real framebuffer and asynchronously browse the resulting PNG.
  step(&mut f,vec![RawEvent::Down(Btn::Select)],&mut now);tap(&mut f,Btn::X,&mut now);step(&mut f,vec![RawEvent::Up(Btn::Select)],&mut now);
  f.render(&mut c,(640,480));f.app().flush_shots();
  let entries=slot_store::ShotDir::new(root.path(),slot_store::Platform::Gba,"Emerald").list().unwrap();
  assert_eq!(entries.len(),1,"the rendered screenshot must be committed");
  let bytes=std::fs::read(&entries[0].path).unwrap();
  let reader=png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
  assert_eq!((reader.info().width,reader.info().height),(640,480));
  std::fs::write(format!("{}/captured-game.png",std::env::var("SLOT_QA_OUTPUT").unwrap()),bytes).unwrap();
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::Screenshots,&mut now);
  capture(&mut f,&mut c,(640,480),"screenshots-menu",&mut now);
  tap(&mut f,Btn::A,&mut now);settle(&mut f,&mut c,&mut now,(640,480));
  assert!(f.app().shot_viewer().is_some());
  capture(&mut f,&mut c,(640,480),"screenshots-grid",&mut now);
  tap(&mut f,Btn::A,&mut now);settle(&mut f,&mut c,&mut now,(640,480));
  capture(&mut f,&mut c,(640,480),"screenshots-full",&mut now);
  tap(&mut f,Btn::A,&mut now);capture(&mut f,&mut c,(640,480),"screenshots-zoom",&mut now);
  tap(&mut f,Btn::B,&mut now);tap(&mut f,Btn::Y,&mut now);assert!(f.app().delete_shot_lines().is_some());capture(&mut f,&mut c,(640,480),"screenshots-delete",&mut now);tap(&mut f,Btn::B,&mut now);
  for _ in 0..4 {tap(&mut f,Btn::B,&mut now);}
  assert!(f.app().shot_viewer().is_none());
  if f.app().in_game_menu().is_some(){tap(&mut f,Btn::Menu,&mut now);}
  step(&mut f,vec![RawEvent::Down(Btn::Select)],&mut now);tap(&mut f,Btn::R1,&mut now);step(&mut f,vec![RawEvent::Up(Btn::Select)],&mut now);tap(&mut f,Btn::Menu,&mut now);
  assert!(!f.app().in_game_hidden().contains(&QuickRow::UndoSave));
  go(&mut f,QuickRow::UndoSave,&mut now);capture(&mut f,&mut c,(640,480),"undo-save-menu",&mut now);
  tap(&mut f,Btn::Menu,&mut now);
  step(&mut f,vec![RawEvent::Down(Btn::Menu)],&mut now);
  for _ in 0..80 {step(&mut f,vec![],&mut now);}
  step(&mut f,vec![RawEvent::Up(Btn::Menu)],&mut now);
  for _ in 0..240 {step(&mut f,vec![],&mut now);if matches!(f.app().phase(),slot::app::Phase::Shelf){break;}}
  assert!(f.app().save_check_visible(), "phase={:?} menu={:?} utility={:?} alarm={}", f.app().phase(), f.app().in_game_menu(), f.app().utility, f.app().card_alarm());
  capture(&mut f,&mut c,(640,480),"save-check-home",&mut now);
  assert!(f.app().save_check_visible());
  for _ in 0..120 {step(&mut f,vec![],&mut now);}
  assert!(!f.app().save_check_visible());
  capture(&mut f,&mut c,(640,480),"save-check-expired",&mut now);
 }

 // Bundled default and every file selected through the actual shelf menu.
 for entry in std::fs::read_dir(common::repo_root().join("card/Wallpapers")).unwrap() {
  let p=entry.unwrap().path();std::fs::copy(&p,d.path().join("Wallpapers").join(p.file_name().unwrap())).unwrap();
 }
 write_slot_state(d.path(),&SlotState{clock_set:true,show_titles:true,..Default::default()}).unwrap();
 
 let mut wallpaper_ui=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(d.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
 wallpaper_ui.upload_faces(&mut c);settle(&mut wallpaper_ui,&mut c,&mut now,(720,480));
 capture(&mut wallpaper_ui,&mut c,(720,480),"wallpaper-default-720",&mut now);
 capture(&mut wallpaper_ui,&mut c,(640,480),"wallpaper-default-640",&mut now);
 let mut wall_frames=Vec::new();
 for (i,name) in wallpaper_ui.app().wallpaper_files().into_iter().enumerate() {
  tap(&mut wallpaper_ui,Btn::Menu,&mut now);go(&mut wallpaper_ui,QuickRow::General,&mut now);tap(&mut wallpaper_ui,Btn::A,&mut now);go(&mut wallpaper_ui,QuickRow::Wallpaper,&mut now);
  if i==0 {tap(&mut wallpaper_ui,Btn::Right,&mut now);}
  tap(&mut wallpaper_ui,Btn::Right,&mut now);
  assert_eq!(wallpaper_ui.app().resolved_wallpaper(),slot_store::WallpaperPick::File(name));
  tap(&mut wallpaper_ui,Btn::B,&mut now);tap(&mut wallpaper_ui,Btn::B,&mut now);
  capture(&mut wallpaper_ui,&mut c,(720,480),&format!("wallpaper-{:02}",i+1),&mut now);
  let frame=c.read_frame();assert!(!wall_frames.contains(&frame),"selecting wallpaper must actually change the rendered background");wall_frames.push(frame);
  assert_eq!(get_error(),0);
 }

 if let Ok(labels) = std::env::var("SLOT_QA_BOXFRONTS") {
  for (dir, ext, flag) in [("GB", "gb", 0u8), ("GBC", "gbc", 0xc0u8)] {
   let sample = common::tmp_root_with_carts(&[]);
   std::fs::create_dir_all(sample.path().join(format!("Games/{dir}"))).unwrap();
   std::fs::create_dir_all(sample.path().join(format!("Labels/{dir}"))).unwrap();
   for stem in if dir=="GB" { ["口袋妖怪 红", "俄罗斯方块", "炸弹人"] } else { ["口袋妖怪 金", "俄罗斯方块DX", "炸弹人MAX 光之勇者"] } {
    let mut rom=vec![0u8;0x150]; rom[0x143]=flag;
    std::fs::write(sample.path().join(format!("Games/{dir}/{stem}.{ext}")),rom).unwrap();
    std::fs::copy(std::path::Path::new(&labels).join(format!("{dir}/{stem}.png")),sample.path().join(format!("Labels/{dir}/{stem}.png"))).unwrap();
   }
   for (suffix,appearance) in [("dark",Appearance::Dark),("light",Appearance::Light)] {
    write_slot_state(sample.path(),&SlotState{clock_set:true,show_titles:true,appearance,..Default::default()}).unwrap();
    let mut f=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(sample.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
    f.upload_faces(&mut c);
    settle(&mut f,&mut c,&mut now,(640,480));
    capture(&mut f,&mut c,(640,480),&format!("boxfront-{dir}-{suffix}"),&mut now);
    assert_eq!(get_error(),0);
   }
  }
 }

 {
  let root=common::tmp_root_with_carts(&["Emerald","Fusion"]);
  write_slot_state(root.path(),&SlotState{clock_set:true,shader_gba:slot_store::Shader::Reflective,..Default::default()}).unwrap();
  let mut f=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(root.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
  f.upload_faces(&mut c);settle(&mut f,&mut c,&mut now,(640,480));
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::Screen,&mut now);tap(&mut f,Btn::A,&mut now);go(&mut f,QuickRow::ScreenGba,&mut now);tap(&mut f,Btn::A,&mut now);
  assert!(f.app().hidden_rows().contains(&QuickRow::GbaColourCorrection));
  assert!(!f.app().colour_correction_for(slot_store::Platform::Gba));
  capture(&mut f,&mut c,(640,480),"reflective-menu",&mut now);
  tap(&mut f,Btn::Right,&mut now);
  assert!(!f.app().hidden_rows().contains(&QuickRow::GbaColourCorrection));
  capture(&mut f,&mut c,(640,480),"correction-restored-menu",&mut now);
 }
 for (platform,ext,var) in [(slot_store::Platform::Gb,"gb","SLOT_PC_ROM_GB"),(slot_store::Platform::Gbc,"gbc","SLOT_PC_ROM_GBC")] {
  let root=common::tmp_root_with_carts(&[]);
  let rom=std::env::var(var).unwrap();
  std::fs::copy(rom,root.path().join(format!("Games/{}/Tetris.{ext}",platform.dir_name()))).unwrap();
  std::fs::copy(std::env::var("SLOT_PC_CORE").unwrap(),root.path().join("System/mgba_libretro.dll")).unwrap();
  write_slot_state(root.path(),&SlotState{clock_set:true,..Default::default()}).unwrap();
  let mut f=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(root.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
  f.upload_faces(&mut c);settle(&mut f,&mut c,&mut now,(640,480));
  tap(&mut f,Btn::Menu,&mut now);go(&mut f,QuickRow::Settings,&mut now);tap(&mut f,Btn::A,&mut now);tap(&mut f,Btn::A,&mut now);
  assert!(f.app().in_game_hidden().contains(&QuickRow::Stretch));assert!(f.app().in_game_hidden().contains(&QuickRow::Original));
  capture(&mut f,&mut c,(640,480),&format!("display-menu-{ext}"),&mut now);
  tap(&mut f,Btn::Menu,&mut now);tap(&mut f,Btn::L1,&mut now);tap(&mut f,Btn::R1,&mut now);
  assert_eq!(f.app().source_rect(),[0.,0.,1.,1.]);assert!(f.app().shown_game_bezel().is_some());
  capture(&mut f,&mut c,(640,480),&format!("original-bezel-{ext}"),&mut now);
 }
 // PG six-stage rendering on the RGSP-sized surface, using a real supplied GB game.
 if let (Ok(dll),Ok(rom))=(std::env::var("SLOT_PC_CORE"),std::env::var("SLOT_PC_ROM_GB")) {
  use slot_retro::{LibretroCore,RetroCore,ButtonMask};
  let scratch=tempfile::tempdir().unwrap();
  let mut core=LibretroCore::open_with(std::path::Path::new(&dll),scratch.path(),scratch.path()).unwrap();
  core.set_option("mgba_gb_colors_preset","0");core.set_option("mgba_gb_colors","Grayscale");
  core.load(std::path::Path::new(&rom)).unwrap();
  for frame in 0..900 {core.run_frame(ButtonMask(if frame%120<3 {ButtonMask::START}else{0}));let _=core.take_audio();}
  let picture=core.video_xrgb8888().to_vec();drop(core);
  c.set_picture([40.0/240.0,8.0/160.0,200.0/240.0,152.0/160.0]);
  c.set_game_source_rect([0.0,0.0,1.0,1.0]);c.set_game_fills_frame(true);c.set_screen_power(1.0);
  c.set_screen_effect(slot_gfx::ScreenEffect::None);c.upload_game(&picture);
  c.begin_frame();c.draw_game();let plain=c.read_frame();
  let mut filtered=Vec::new();
  for (effect,name) in [(slot_gfx::ScreenEffect::PgMono,"pg-mono"),(slot_gfx::ScreenEffect::PgGreen,"pg-green")] {
   c.set_screen_effect(effect);c.upload_game(&picture);c.begin_frame();c.draw_game();
   assert_eq!(get_error(),0,"PG pass must not raise GL errors");
   let frame=c.read_frame();assert_ne!(frame,plain,"PG shader must not silently fall back");
   let(w,h)=c.frame_size();let output=std::env::var("SLOT_QA_OUTPUT").unwrap();png(&format!("{output}/{name}.png"),w,h,&frame);
   // The original 240x160 canvas has 40px side bars and 8px top/bottom bars.
   assert!(frame.chunks_exact(4).take((w/10) as usize).all(|p|p[..3]==[0,0,0]));
   filtered.push(frame);
  }
  assert_ne!(filtered[0],filtered[1],"PG palettes must be distinct");

  // History advances on new emulated frames, never on redraws of a paused picture.
  c.set_screen_effect(slot_gfx::ScreenEffect::PgMono);
  let white=vec![255u8;240*160*4];let black=vec![0u8;240*160*4];
  for _ in 0..8 {c.upload_game(&white);}
  c.upload_game(&black);c.begin_frame();c.draw_game();let transition=c.read_frame();
  c.begin_frame();c.draw_game();assert_eq!(transition,c.read_frame(),"redrawing a paused frame must not advance LCD history");
  for _ in 0..8 {c.upload_game(&black);}
  c.begin_frame();c.draw_game();assert_ne!(transition,c.read_frame(),"LCD response must settle over source frames");
  assert_eq!(get_error(),0);
  // Actual menu labels, including both PG values and the existing Chinese font.
  let menu_root=common::tmp_root_with_gb_carts(&["Tetris","Zelda"]);
  write_slot_state(menu_root.path(),&SlotState{clock_set:true,shader_gb:slot_store::Shader::PgMono,..Default::default()}).unwrap();
  let mut menu=Frontend::boot_with(Box::new(slot_power::SimPlatform::at(menu_root.path().to_path_buf())),Box::new(slot::audio::StubSink::draining()));
  menu.upload_faces(&mut c);settle(&mut menu,&mut c,&mut now,(640,480));
  tap(&mut menu,Btn::Menu,&mut now);go(&mut menu,QuickRow::Screen,&mut now);tap(&mut menu,Btn::A,&mut now);
  go(&mut menu,QuickRow::ScreenGb,&mut now);tap(&mut menu,Btn::A,&mut now);go(&mut menu,QuickRow::GbShader,&mut now);
  capture(&mut menu,&mut c,(640,480),"pg-menu-mono",&mut now);
  tap(&mut menu,Btn::Right,&mut now);
  assert_eq!(menu.app().quick_value(QuickRow::GbShader),Some(slot_ui::QuickValue::PgGreen));
  capture(&mut menu,&mut c,(640,480),"pg-menu-green",&mut now);
  // A fresh compositor, with failure injected, must still draw the ordinary picture.
  std::env::set_var("SLOT_TEST_PG_ERROR","1");
  let mut fallback=Compositor::new(&a).unwrap();fallback.set_picture([40.0/240.0,8.0/160.0,200.0/240.0,152.0/160.0]);
  fallback.set_game_fills_frame(true);fallback.upload_game(&picture);fallback.set_screen_power(1.0);
  fallback.set_screen_effect(slot_gfx::ScreenEffect::None);fallback.begin_frame();fallback.draw_game();let unfiltered=fallback.read_frame();
  fallback.set_screen_effect(slot_gfx::ScreenEffect::PgMono);fallback.begin_frame();fallback.draw_game();assert_eq!(unfiltered,fallback.read_frame());
  std::env::remove_var("SLOT_TEST_PG_ERROR");assert_eq!(get_error(),0);
 }
 println!("PASS actual merged frontend: 4:3 and 3:2 shelves, both themes, native menus, custom controls, A-Z overlay, help and credits rasterized through GLES");
}}


unsafe fn create_angle() -> Angle {
    let base=std::env::var("SLOT_TEST_ANGLE").unwrap();
    let a=Angle{gles:Library::new(format!("{base}/libGLESv2.dll")).unwrap(),egl:Library::new(format!("{base}/libEGL.dll")).unwrap()};
    let display=a.egl.get::<unsafe extern "system" fn(*const c_void)->*mut c_void>(b"eglGetDisplay").unwrap()(std::ptr::null());
    let init=a.egl.get::<unsafe extern "system" fn(*mut c_void,*mut i32,*mut i32)->u32>(b"eglInitialize").unwrap();
    let(mut major,mut minor)=(0,0);assert_ne!(init(display,&mut major,&mut minor),0,"EGL initialize");
    let attrs=[0x3033,1,0x3040,4,0x3024,8,0x3023,8,0x3022,8,0x3038];
    let(mut cfg,mut n)=(std::ptr::null_mut(),0);
    assert_ne!(a.egl.get::<unsafe extern "system" fn(*mut c_void,*const i32,*mut *mut c_void,i32,*mut i32)->u32>(b"eglChooseConfig").unwrap()(display,attrs.as_ptr(),&mut cfg,1,&mut n),0);assert!(n>0);
    let pa=[0x3057,720,0x3056,480,0x3038];
    let surface=a.egl.get::<unsafe extern "system" fn(*mut c_void,*mut c_void,*const i32)->*mut c_void>(b"eglCreatePbufferSurface").unwrap()(display,cfg,pa.as_ptr());assert!(!surface.is_null());
    let ca=[0x3098,2,0x3038];
    let ctx=a.egl.get::<unsafe extern "system" fn(*mut c_void,*mut c_void,*mut c_void,*const i32)->*mut c_void>(b"eglCreateContext").unwrap()(display,cfg,std::ptr::null_mut(),ca.as_ptr());assert!(!ctx.is_null());
    assert_ne!(a.egl.get::<unsafe extern "system" fn(*mut c_void,*mut c_void,*mut c_void,*mut c_void)->u32>(b"eglMakeCurrent").unwrap()(display,surface,surface,ctx),0);
    a
}

#[test]
#[ignore = "Requires a Windows ANGLE GLES2 installation in SLOT_TEST_ANGLE"]
fn game_mix_ghost_and_gb_fit_render_at_the_expected_pixels() { unsafe {
    use slot_gfx::{FrameBlend, Lcd, ScreenEffect, Sizing};
    let angle = create_angle();
    let mut c = Compositor::new(&angle).unwrap();
    c.set_screen_power(1.0);
    c.set_screen_effect(ScreenEffect::None);
    c.set_lcd(Lcd::Gba);
    let grayscale = |intensity| [intensity, intensity, intensity, 255].repeat((slot_gfx::SRC_W * slot_gfx::SRC_H) as usize);
    fn read(c: &mut Compositor, x: usize, y: usize) -> u8 {
        c.begin_frame();
        c.draw_game();
        c.read_frame()[(y * 720 + x) * 4]
    }
    c.upload_game(&grayscale(255));
    c.upload_game(&grayscale(0));
    assert_eq!(read(&mut c,360,240),0);
    c.set_frame_blend(FrameBlend::Mix);
    assert!(read(&mut c,360,240).abs_diff(128)<=1);
    c.set_frame_blend(FrameBlend::Ghosting);
    let trail = read(&mut c,360,240);
    assert!(trail>0 && trail<125);
    c.upload_game(&grayscale(0));
    assert!(read(&mut c,360,240)<trail);
    c.set_frame_blend(FrameBlend::Off);
    c.upload_game(&grayscale(255));
    c.set_game_layout(slot_gfx::game_layout((720,480),(160,144),Sizing::Integer));
    assert!(read(&mut c,360,4)<240);
    assert_eq!(read(&mut c,360,30),255);
    c.set_game_layout(slot_gfx::game_layout((720,480),(160,144),Sizing::Fit));
    assert_eq!(read(&mut c,360,4),255);
    assert!(read(&mut c,80,240)<240);
}}

#[test]
#[ignore = "requires Windows ANGLE"]
fn console_native_checkerboard() { unsafe {
    let angle = create_angle();
    let mut c=Compositor::new(&angle).unwrap();
    c.set_screen_power(1.0);
    c.set_screen_effect(slot_gfx::ScreenEffect::None);
    for (width,height) in [(720,480),(640,480),(720,720)] { c.fit((width,height)); c.begin_frame(); assert_eq!(c.frame_size(),(width,height));
    for (pw,ph) in [(256u32,224u32),(256,240),(512,224)] {
        let scale=(width/pw).min(height/ph);
        let (x,y)=((width-pw*scale)/2,(height-ph*scale)/2);
        let mut data=Vec::new();
        for _ in 0..ph {for col in 0..pw {
            let ink=if col%2==0 {255} else {0};
            data.extend_from_slice(&[ink,ink,ink,255]);
        }}
        c.set_game_layout(slot_gfx::GameLayout{panel:true,rect:[x as f32*720./width as f32,y as f32*480./height as f32,(pw*scale) as f32*720./width as f32,(ph*scale) as f32*480./height as f32]});
        c.upload_sized(&data,(pw,ph));
        c.begin_frame(); c.draw_game();
        let pixels=c.read_frame();
        for col in 0..pw*scale {
            let idx=(((height/2)*width+x+col)*4) as usize;
            assert_eq!(pixels[idx]>128,(col/scale)%2==0,"{pw}x{ph} column {col}");
        }
    }
}}}

#[test]
#[ignore = "needs Windows ANGLE and decoded GBA intro frame"]
fn gba_movie_shaders() { unsafe {
    let angle=create_angle();
    let mut c=Compositor::new(&angle).unwrap();
    c.set_screen_power(1.0);
    let dir=std::env::var("SLOT_QA_OUTPUT").unwrap();
    let source=std::fs::read(format!("{dir}/frame.raw")).unwrap();
    let mut seen=Vec::new();
    use slot_gfx::ScreenEffect::*;
    for (mode,label) in [(None,"off"),(Lcd3x,"lcd"),(Grid,"grid"),(Dot,"dot"),(FourPass,"reflective"),(RetroDot,"retro-dot")] {
        c.set_screen_effect(mode);
        c.upload_sized(&source,(480,320));
        c.begin_frame();c.draw_game();
        let result=c.read_frame();
        assert!(seen.iter().all(|other|other!=&result),"{label}");
        png(&format!("{dir}/{label}.png"),720,480,&result);
        seen.push(result);
    }
}}

#[test]
#[ignore = "requires Windows ANGLE and original test scenes in SLOT_QA_OUTPUT"]
fn tv_crt_previews() {
    use slot_gfx::ScreenEffect::*;
    let angle = unsafe { create_angle() };
    let mut c = Compositor::new(&angle).unwrap();
    c.set_screen_power(1.0);
    let dir = std::env::var("SLOT_QA_OUTPUT").unwrap();
    for (name, h) in [("FC", 240), ("SFC", 224)] {
        let source = std::fs::read(format!("{dir}/{name}.raw")).unwrap();
        c.upload_sized(&source, (256, h));
        for (w, panel_h) in [(640, 480), (720, 720)] {
            c.fit((w, panel_h));
            let x = (w - 512) / 2;
            let y = if w == panel_h { (24 + 600 - h * 2) / 2 } else { (panel_h - h * 2) / 2 };
            c.set_game_layout(slot_gfx::GameLayout { panel: true, rect: [
                x as f32 * 720.0 / w as f32, y as f32 * 480.0 / panel_h as f32,
                512.0 * 720.0 / w as f32, h as f32 * 960.0 / panel_h as f32,
            ] });
            let mut results = Vec::new();
            for (index, mode) in [None, CrtZfast, CrtOneTap, CrtSoft, None].into_iter().enumerate() {
                c.set_screen_effect(mode);
                c.begin_frame();
                c.draw_game();
                let frame = c.read_frame();
                if index == 4 { assert_eq!(frame, results[0]); break; }
                assert!(results.iter().all(|earlier| earlier != &frame));
                png(&format!("{dir}/{name}-{w}-{index:02}.png"), w, panel_h, &frame);
                results.push(frame);
            }
        }
    }
}

#[test]
#[ignore = "requires a Windows ANGLE GLES2 installation in SLOT_TEST_ANGLE"]
fn recording_output_fills_a_fractionally_scaled_window() {
    let angle = unsafe { create_angle() };
    let mut compositor = Compositor::new(&angle).unwrap();
    let size = (1080, 720);
    compositor.fit(size);
    compositor.begin_frame();
    compositor.draw_list(&[slot_gfx::Draw::Rect {
        x: 0.0,
        y: 0.0,
        w: OUT_W as f32,
        h: OUT_H as f32,
        colour: [1.0, 0.0, 0.0, 1.0],
    }]);
    let previous = compositor.read_window(size);
    assert_eq!(&previous[..4], &[0, 0, 0, 255]);
    compositor.set_fit_window_output(true);
    let recording = compositor.read_window(size);
    assert_eq!(compositor.frame_size(), (OUT_W, OUT_H));
    assert!(recording.chunks_exact(4).all(|pixel| pixel == [255, 0, 0, 255]));
}
