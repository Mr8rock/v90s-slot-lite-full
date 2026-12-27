mod common;
use slot::app::App;
use slot::video_mode::{VideoMode,video_mode_for};
use slot_input::{Action,Btn};
use slot_store::{Shader,SlotState,Platform,write_slot_state,read_slot_state};
use slot_ui::{QuickRow,QuickValue,Toast};
fn key(a:&mut App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn menu(a:&mut App,row:QuickRow){
 for _ in 0..20 {if a.in_game_menu()==Some(row){return;}key(a,Btn::Down);}
 panic!("missing menu {row:?}");
}
#[test]
fn gb_and_gbc_stretch_options_are_hidden_and_legacy_actions_do_nothing(){
 for platform in [Platform::Gb,Platform::Gbc] {
  let d=if platform==Platform::Gb {common::tmp_root_with_gb_carts(&["Tetris"])}else{common::tmp_root_with_gbc_carts(&["Tetris"])};
  write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(platform),..Default::default()}).unwrap();
  let mut a=App::boot(d.path());a.set_platform(platform);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();for _ in 0..120{a.update(1./60.);}
  assert!(a.in_game_hidden().contains(&QuickRow::Stretch));assert!(a.in_game_hidden().contains(&QuickRow::Original));
  for action in [Action::GbStretch,Action::GbOriginal,Action::GbaDown(Btn::L1),Action::GbaDown(Btn::R1)] {a.apply(action);assert_eq!(a.source_rect(),[0.,0.,1.,1.]);}
  assert_eq!(video_mode_for(d.path(),"Tetris"),VideoMode::Actual);
 }
}
#[test]
fn reflective_is_the_only_gba_four_pass_option_and_roundtrips(){
 assert!(!Shader::GBA.contains(&Shader::FourPass));
 assert_eq!(Shader::Dot.step(&Shader::GBA,true),Shader::Reflective);
 assert_eq!(Shader::Off.step(&Shader::GBA,false),Shader::Reflective);
 assert!(Shader::GB.contains(&Shader::FourPass));assert!(Shader::GBC.contains(&Shader::FourPass));
 assert_eq!(Shader::Reflective.step(&Shader::GBA,true),Shader::Off);
 assert!(!Shader::GB.contains(&Shader::Reflective));assert!(!Shader::GBC.contains(&Shader::Reflective));
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);
 let mut a=common::app_playing_in(d.path(),"Emerald");
 for _ in 0..6 {if a.screen_shader()==Shader::Reflective {break;}a.apply(Action::ShaderNext);}
 assert_eq!(a.screen_shader(),Shader::Reflective);
 assert_eq!(a.quick_value(QuickRow::GbaShader),Some(QuickValue::Reflective));
 assert_eq!(a.toast(),Some(Toast::ShaderReflective));
 assert_eq!(read_slot_state(d.path()).shader_gba,Shader::Reflective);
}
