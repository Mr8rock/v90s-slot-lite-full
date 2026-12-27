mod common;
use common::{app_playing_in,tmp_root_with_carts,boot,panel};
use slot::app::Phase;
use slot_input::{Action,Btn,Gestures,RawEvent,MENU_HOLD_MS};
use slot_store::{read_slot_state,write_slot_state,SlotState,Shader,ButtonLayout,StateRing,Platform,Core};
use slot_ui::QuickRow;
use std::time::Duration;
fn press(a:&mut slot::app::App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
#[test]
fn legacy_r11_settings_migrate_and_roundtrip_without_resetting() {
 let d=tmp_root_with_carts(&["Emerald"]);
 let old="cart=\ncart_platform=\nbrightness=4\nblue_light=1\nvolume=36\nvolume_hp=28\nmuted=0\nmuted_hp=0\nclock_set=1\nutc_offset_min=480\nrumble=1\nff_speed=6\nff_sound=0\ncolour_correction=1\nshader_gba=four-pass\nshader_gb=grid\neject_save=1\nturbo=0\nrewind=1\ngb_palettes=0\ngb_palette=Grayscale\nbutton_layout=both\nshow_rom_title=0\nlid_minutes=30\n";
 std::fs::write(d.path().join("Config/slot.state"),old).unwrap();
 let s=read_slot_state(d.path());assert_eq!(s.button_layout,ButtonLayout::Both);assert_eq!(s.lid_minutes,30);assert!(!s.show_titles);assert_eq!(s.shader_gba,Shader::Reflective);assert_eq!(s.ff_speed,6);assert_eq!(s.brightness,4);assert_eq!(s.runahead,0);assert!(!s.colour_correction_gba && s.colour_correction_gb && s.colour_correction_gbc);
 write_slot_state(d.path(),&s).unwrap();assert_eq!(read_slot_state(d.path()),s);
 assert_eq!(slot_store::WallpaperPick::Default.label(),"默认");
 assert_eq!(slot_store::WallpaperPick::Blur.key(),"default_blur");
 assert_eq!(slot_store::BezelPick::None.label(),"关闭");
 assert_eq!(slot_store::BezelPick::Default.key(),"default");
}
#[test]
fn native_menu_opens_empty_album_and_returns_to_menu() {
 let d=tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=app_playing_in(d.path(),"Emerald");
 a.apply(Action::QuickMenu);assert_eq!(a.in_game_menu(),Some(QuickRow::States));press(&mut a,Btn::A);
 let (title,rows,_)=a.utility_text().unwrap();assert_eq!(title,"即时存档相册");assert!(rows.is_empty());
 press(&mut a,Btn::B);assert!(a.utility_text().is_none());assert_eq!(a.in_game_menu(),Some(QuickRow::States));
}
#[test]
fn native_menu_opens_existing_album_and_cheats_keep_their_state() {
 let d=tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=app_playing_in(d.path(),"Emerald");
 a.apply(Action::SaveState);a.apply(Action::QuickMenu);press(&mut a,Btn::A);assert!(matches!(a.phase(),Phase::Polaroids{..}));press(&mut a,Btn::B);assert_eq!(a.in_game_menu(),Some(QuickRow::States));
 let dir=d.path().join("Cheats/GBA/mgba");std::fs::create_dir_all(&dir).unwrap();std::fs::write(dir.join("Emerald.cht"),"cheat0_desc=金钱\ncheat0_code=8203FFF0 1234\ncheat0_enable=true\n").unwrap();
 press(&mut a,Btn::Down);assert_eq!(a.in_game_menu(),Some(QuickRow::Cheats));press(&mut a,Btn::A);assert_eq!(a.cheat_rows.len(),1);assert!(!a.cheat_rows[0].enabled);
 press(&mut a,Btn::A);assert_eq!(a.cheat_pending.take(),Some(vec!["8203FFF0 1234".into()]));press(&mut a,Btn::B);assert_eq!(a.in_game_menu(),Some(QuickRow::States));
 press(&mut a,Btn::Down);press(&mut a,Btn::A);assert!(a.cheat_rows[0].enabled);press(&mut a,Btn::A);assert_eq!(a.cheat_pending.take(),Some(Vec::new()));
}
#[test]
fn lid_timeout_respects_three_ten_thirty_and_never() {
 for minutes in [3,10,30,0] {
  let d=tmp_root_with_carts(&["Emerald"]);write_slot_state(d.path(),&SlotState{clock_set:true,lid_minutes:minutes,..Default::default()}).unwrap();let mut a=boot(d.path());a.set_power(panel(d.path(),Duration::from_secs(180)).0);a.apply(Action::LidClose);let start=a.now();
  if minutes==0 {a.tick_ms(start+1_800_001);assert!(!a.powering_off());}
  else {let elapsed=u64::from(minutes)*60000;a.tick_ms(start+elapsed-1);assert!(!a.powering_off());a.tick_ms(start+elapsed);assert!(a.powering_off());}
 }
}
#[test]
fn repeated_m_taps_never_open_album_but_hold_still_ejects() {
 let mut g=Gestures::new();for t in [0,150,300] {assert!(g.feed(RawEvent::Down(Btn::Menu),t).is_empty());assert_eq!(g.feed(RawEvent::Up(Btn::Menu),t+40),vec![Action::QuickMenu]);}
 assert!(g.feed(RawEvent::Down(Btn::Menu),500).is_empty());assert_eq!(g.tick(500+MENU_HOLD_MS),vec![Action::Eject]);
}
#[test]
fn recursive_chinese_scan_and_picker_follow_the_same_initial_groups() {
 let d=tmp_root_with_carts(&["Emerald"]);let sub=d.path().join("Games/GBA/子目录");std::fs::create_dir_all(&sub).unwrap();for name in ["星之卡比1 梦之泉","星之卡比2 镜之大迷宫","口袋妖怪"] {std::fs::write(sub.join(format!("{name}.GBA")),vec![0u8;256]).unwrap();}
 let mut a=boot(d.path());assert_eq!(a.carts().count(),4);press(&mut a,Btn::X);
 while a.letter_picker!=Some(23) {press(&mut a,Btn::Right);}
 press(&mut a,Btn::A);assert!(a.selected_stem().unwrap().starts_with("星之卡比"));
 assert_eq!(slot_store::initial(a.selected_stem().unwrap()),'X');
 assert!(StateRing::new(d.path(),Platform::Gba,Core::Mgba,"Emerald").read_resume().unwrap().is_none());
}

#[test]
fn button_presets_live_under_controls_and_wrap_through_all_modes() {
 assert!(!QuickRow::GAME.contains(&QuickRow::ButtonLayout));
 let d=tmp_root_with_carts(&["Emerald","Fusion"]);let mut a=boot(d.path());a.apply(Action::QuickMenu);
 for _ in 0..3 {press(&mut a,Btn::Down);}press(&mut a,Btn::A);assert_eq!(a.utility,Some((4,0)));
 for expected in [ButtonLayout::SwapShoulders,ButtonLayout::XyShoulders,ButtonLayout::Both,ButtonLayout::Off] {
  press(&mut a,Btn::Right);assert_eq!(a.button_layout(),expected);assert_eq!(a.utility,Some((4,0)));
  if matches!(expected,ButtonLayout::XyShoulders|ButtonLayout::Both){assert!(!a.turbo());}
 }
 press(&mut a,Btn::B);assert!(a.utility.is_none());assert_eq!(a.quick_menu(),Some(QuickRow::Controls));
}

#[test]
fn combined_mapping_keeps_lr_held_until_both_physical_keys_are_released() {
 use slot::input::remap::Remap;
 for (shoulder,xy,logical) in [(Btn::L2,Btn::X,Btn::L1),(Btn::R2,Btn::Y,Btn::R1)] {
  for (first,second) in [(shoulder,xy),(xy,shoulder)] {
   let mut map=Remap::default();
   assert_eq!(map.feed(RawEvent::Down(first),ButtonLayout::Both),Some(RawEvent::Down(logical)));
   assert_eq!(map.feed(RawEvent::Down(second),ButtonLayout::Both),None);
   assert_eq!(map.feed(RawEvent::Up(first),ButtonLayout::Off),None);
   assert_eq!(map.feed(RawEvent::Up(second),ButtonLayout::Off),Some(RawEvent::Up(logical)));
  }
 }
 let mut map=Remap::default();
 assert_eq!(map.feed(RawEvent::Down(Btn::L1),ButtonLayout::Both),Some(RawEvent::Down(Btn::L2)));
 assert_eq!(map.feed(RawEvent::Up(Btn::L1),ButtonLayout::Both),Some(RawEvent::Up(Btn::L2)));
 assert_eq!(map.feed(RawEvent::Down(Btn::R1),ButtonLayout::Both),Some(RawEvent::Down(Btn::R2)));
 assert_eq!(map.feed(RawEvent::Up(Btn::R1),ButtonLayout::Both),Some(RawEvent::Up(Btn::R2)));
}

#[test]
fn all_289_legacy_names_are_scanned_and_az_jumps_to_the_right_group() {
 let names:Vec<&str>=include_str!("fixtures/upgrade_rom_names.txt").lines().collect();assert_eq!(names.len(),289);
 let d=tmp_root_with_carts(&[]);
 for name in &names {std::fs::write(d.path().join("Games/GBA").join(format!("{name}.gba")),vec![0u8;256]).unwrap();}
 let mut a=boot(d.path());let scanned:std::collections::HashSet<_>=a.carts().map(|c|c.stem.clone()).collect();
 assert_eq!(scanned.len(),289);for name in &names {assert!(scanned.contains(*name),"missing {name}");}
 assert!(scanned.contains("星之卡比1 梦之泉"));assert!(scanned.contains("星之卡比2 镜之大迷宫"));
 for i in 0..26u8 {let letter=(b'A'+i) as char;if !names.iter().any(|name|slot_store::initial(name)==letter){continue;}
  press(&mut a,Btn::X);for _ in 0..26 {if a.letter_picker==Some(i){break;}press(&mut a,Btn::Right);}assert_eq!(a.letter_picker,Some(i));
  press(&mut a,Btn::A);assert_eq!(slot_store::initial(a.selected_stem().unwrap()),letter);
 }
}
