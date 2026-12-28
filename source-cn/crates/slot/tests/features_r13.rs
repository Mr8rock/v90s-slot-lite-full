mod common;
use slot::app::App;
use slot_input::{Action,Btn};
use slot_store::{Shader,SlotState,Platform,write_slot_state,read_slot_state};
use slot_ui::{QuickRow,QuickValue};
fn key(a:&mut App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn go(a:&mut App,row:QuickRow){for _ in 0..24 {if a.quick_menu()==Some(row)||a.in_game_menu()==Some(row){return;}key(a,Btn::Down);}panic!("missing row {row:?}");}
fn prepare(root:&std::path::Path,shader:Shader){write_slot_state(root,&SlotState{clock_set:true,shader_gba:shader,colour_correction_gba:true,colour_correction_gb:true,colour_correction_gbc:true,..Default::default()}).unwrap();}
#[test]
fn main_menu_disables_correction_hides_row_and_restores_normal_toggle_on_other_shader(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);prepare(d.path(),Shader::Dot);let mut a=App::boot(d.path());
 a.apply(Action::QuickMenu);go(&mut a,QuickRow::Screen);key(&mut a,Btn::A);go(&mut a,QuickRow::ScreenGba);key(&mut a,Btn::A);
 assert_eq!(a.quick_menu(),Some(QuickRow::GbaShader));assert!(a.colour_correction_for(Platform::Gba));
 key(&mut a,Btn::Right);assert_eq!(a.quick_value(QuickRow::GbaShader),Some(QuickValue::Reflective));
 assert!(!a.colour_correction_for(Platform::Gba));assert_eq!(a.take_colour_correction(),Some(false));
 assert!(a.hidden_rows().contains(&QuickRow::GbaColourCorrection));
 let saved=read_slot_state(d.path());assert!(!saved.colour_correction_gba);assert!(saved.colour_correction_gb&&saved.colour_correction_gbc);
 key(&mut a,Btn::Down);assert_ne!(a.quick_menu(),Some(QuickRow::GbaColourCorrection));go(&mut a,QuickRow::GbaShader);
 key(&mut a,Btn::Left);assert!(!a.hidden_rows().contains(&QuickRow::GbaColourCorrection));assert!(!a.colour_correction_for(Platform::Gba));
 key(&mut a,Btn::Down);assert_eq!(a.quick_menu(),Some(QuickRow::GbaColourCorrection));key(&mut a,Btn::Right);assert!(a.colour_correction_for(Platform::Gba));
}
#[test]
fn ingame_menu_and_shader_shortcut_disable_live_correction_and_block_toggle(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=common::app_playing_in(d.path(),"Emerald");
 a.apply(Action::ColourCorrectionToggle);assert!(a.colour_correction_for(Platform::Gba));a.take_colour_correction();
 for _ in 0..5 {if a.screen_shader()==Shader::Reflective{break;}a.apply(Action::ShaderNext);}
 assert_eq!(a.screen_shader(),Shader::Reflective);assert_eq!(a.take_colour_correction(),Some(false));
 for panel in [(640,480),(720,480)] {a.set_panel(panel);assert!(a.in_game_hidden().contains(&QuickRow::ColourCorrection));}
 for _ in 0..3 {a.apply(Action::ColourCorrectionToggle);}assert!(!a.colour_correction_for(Platform::Gba));assert!(!read_slot_state(d.path()).colour_correction_gba);
 a.apply(Action::QuickMenu);go(&mut a,QuickRow::Settings);key(&mut a,Btn::A);key(&mut a,Btn::A);
 assert_eq!(a.in_game_menu(),Some(QuickRow::Shader));key(&mut a,Btn::Down);assert_ne!(a.in_game_menu(),Some(QuickRow::ColourCorrection));go(&mut a,QuickRow::Shader);
 key(&mut a,Btn::Right);assert_eq!(a.screen_shader(),Shader::Off);assert!(!a.in_game_hidden().contains(&QuickRow::ColourCorrection));
 key(&mut a,Btn::Down);assert_eq!(a.in_game_menu(),Some(QuickRow::ColourCorrection));key(&mut a,Btn::Right);assert!(a.colour_correction_for(Platform::Gba));
 go(&mut a,QuickRow::Shader);key(&mut a,Btn::Left);assert_eq!(a.screen_shader(),Shader::Reflective);assert!(!a.colour_correction_for(Platform::Gba));assert_eq!(a.take_colour_correction(),Some(false));
}
#[test]
fn reflective_boot_and_legacy_four_pass_ignore_stale_enabled_correction(){
 for legacy in [false,true] {
  let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);prepare(d.path(),Shader::Reflective);
  let path=d.path().join("Config/slot.state");let mut text=std::fs::read_to_string(&path).unwrap().replace("colour_correction_gba=0\n","colour_correction_gba=1\n");
  if legacy{text=text.replace("shader_gba=reflective","shader_gba=four-pass");}std::fs::write(&path,text).unwrap();
  let a=App::boot(d.path());assert!(!a.colour_correction_for(Platform::Gba));assert!(a.hidden_rows().contains(&QuickRow::GbaColourCorrection));assert!(a.colour_correction_for(Platform::Gb));assert!(a.colour_correction_for(Platform::Gbc));
 }
}
#[test]
fn gb_and_gbc_keep_independent_correction_even_when_gba_uses_reflective(){
 for p in [Platform::Gb,Platform::Gbc] {
  let d=if p==Platform::Gb {common::tmp_root_with_gb_carts(&["Tetris"])}else{common::tmp_root_with_gbc_carts(&["Tetris"])};
  write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(p),shader_gba:Shader::Reflective,..Default::default()}).unwrap();
  let mut a=App::boot(d.path());a.set_platform(p);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();for _ in 0..120{a.update(1./60.);}
  assert!(!a.in_game_hidden().contains(&QuickRow::ColourCorrection));a.apply(Action::ColourCorrectionToggle);assert!(a.colour_correction_for(p));assert!(!a.colour_correction_for(Platform::Gba));
 }
}
#[test]
fn every_other_gba_shader_keeps_correction_available(){
 for shader in Shader::GBA {if shader==Shader::Reflective{continue;}
  let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);prepare(d.path(),shader);let a=App::boot(d.path());assert!(a.colour_correction_for(Platform::Gba));assert!(!a.hidden_rows().contains(&QuickRow::GbaColourCorrection));
 }
}
