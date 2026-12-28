mod common;
use slot::{app::App,session::Session,video_mode::{VideoMode,write_video_mode,VIDEO_MODE_FILE},controls::{Controls,KEYS}};
use slot_store::{Platform,SlotState,BezelPick,write_slot_state};
use slot_input::{Action,Btn,RawEvent};
use slot_ui::QuickRow;
fn key(a:&mut App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn root(p:Platform)->tempfile::TempDir {if p==Platform::Gb{common::tmp_root_with_gb_carts(&["Tetris","Zzz"])}else{common::tmp_root_with_gbc_carts(&["Tetris","Zzz"])}}
fn playing(p:Platform)->(tempfile::TempDir,App){let d=root(p);write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(p),..Default::default()}).unwrap();let mut a=App::boot(d.path());a.set_platform(p);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();for _ in 0..120{a.update(1./60.);} (d,a)}
#[test]
fn legacy_stretch_is_ignored_at_real_session_start_and_shoulders_do_not_restore_it(){
 let _lock=common::core_lock();
 for p in [Platform::Gb,Platform::Gbc] {
  let d=root(p);write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(p),..Default::default()}).unwrap();write_video_mode(d.path(),"Tetris",VideoMode::Stretch).unwrap();
  let before=std::fs::read(d.path().join(VIDEO_MODE_FILE)).unwrap();let mut s=Session::boot(d.path().to_path_buf());
  let end=std::time::Instant::now()+std::time::Duration::from_secs(10);while !matches!(s.app().phase(),slot::app::Phase::Playing{..}){assert!(std::time::Instant::now()<end);s.update(1./60.);std::thread::sleep(std::time::Duration::from_millis(1));}
  assert_eq!(s.app().source_rect(),[0.,0.,1.,1.]);
  for b in [Btn::L1,Btn::R1]{s.feed([RawEvent::Down(b)],10_000);s.feed([RawEvent::Up(b)],10_020);assert_eq!(s.app().source_rect(),[0.,0.,1.,1.]);}
  assert_eq!(std::fs::read(d.path().join(VIDEO_MODE_FILE)).unwrap(),before);
 }
}
#[test]
fn hidden_options_and_removed_actions_cannot_enable_stretch_on_either_platform(){
 for p in [Platform::Gb,Platform::Gbc] {let (_d,mut a)=playing(p);
  for custom in [false,true] {let mut c=Controls::default();c.game=custom;assert!(a.save_controls(c));
   for panel in [(640,480),(720,480)] {a.set_panel(panel);a.set_video_mode(VideoMode::Stretch);assert_eq!(a.source_rect(),[0.,0.,1.,1.]);assert!(a.taken_buttons().is_empty());
    for row in [QuickRow::Stretch,QuickRow::Original]{assert!(a.in_game_hidden().contains(&row));}
    for action in [Action::GbStretch,Action::GbOriginal,Action::GbaDown(Btn::L1),Action::GbaDown(Btn::R1)]{a.apply(action);assert_eq!(a.source_rect(),[0.,0.,1.,1.]);}
   }
  }
 }
}
#[test]
fn gb_and_gbc_default_bezels_are_enabled_and_ags_falls_back_on_native_panels(){
 for p in [Platform::Gb,Platform::Gbc]{let (d,mut a)=playing(p);
  for panel in [(640,480),(720,480)]{a.set_panel(panel);assert_eq!(a.resolved_bezel(p),BezelPick::Default);a.set_game_bezel(Some(slot_ui::TexId::from_raw(123)));a.set_video_mode(VideoMode::Stretch);assert_eq!(a.shown_game_bezel(),Some(slot_ui::TexId::from_raw(123)));}
  let mut state=slot_store::read_slot_state(d.path());state.bezel_gb=BezelPick::Ags102;state.bezel_gbc=BezelPick::Ags102;write_slot_state(d.path(),&state).unwrap();let mut a=App::boot(d.path());a.set_panel((720,480));assert_eq!(a.resolved_bezel(p),BezelPick::Default);
 }
}
#[test]
fn new_shortcut_explanation_opens_from_mapping_editor_and_returns_without_changes(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=common::boot(d.path());a.apply(Action::QuickMenu);
 while a.quick_menu()!=Some(QuickRow::Controls){key(&mut a,Btn::Down);}key(&mut a,Btn::A);key(&mut a,Btn::Down);key(&mut a,Btn::A);assert_eq!(a.utility,Some((6,0)));
 key(&mut a,Btn::Down);key(&mut a,Btn::A);assert!(a.controls().game);let before=a.controls().clone();let idx=0;key(&mut a,Btn::Up);
 for _ in 0..idx{key(&mut a,Btn::Down);}assert_eq!(a.utility_text().unwrap().1[idx],"※开启游戏自定义按键后快捷键说明");key(&mut a,Btn::A);assert_eq!(a.utility,Some((10,0)));
 let (_,rows,_)=a.utility_text().unwrap();let text=rows.join("\n");for word in ["M + R1 / L1","M + L2 / R2","M + A / B","M + 左","M + 上 / 下","M + X","M + Y","实体按键","连发","快捷键已移除"]{assert!(text.contains(word),"{word}");}
 key(&mut a,Btn::Right);assert_eq!(a.utility.unwrap().1,6);key(&mut a,Btn::B);assert_eq!(a.utility,Some((6,idx)));assert_eq!(a.controls(),&before);
}
#[test]
fn normal_shortcut_help_no_longer_advertises_stretch(){
 let text=slot_ui::navigation::HELP.join("\n");assert!(!text.contains("拉伸显示"));assert!(!text.contains("R1 原始比例"));
}

