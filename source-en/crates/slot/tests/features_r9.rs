mod common;
use slot::app::App;
use slot_input::Action;
use slot_store::{SlotState,Platform,write_slot_state,read_slot_state};
#[test]
fn all_eight_correction_combinations_roundtrip_independently(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);
 for mask in 0..8 {
  let s=SlotState{colour_correction_gba:mask&1!=0,colour_correction_gb:mask&2!=0,colour_correction_gbc:mask&4!=0,..Default::default()};
  write_slot_state(d.path(),&s).unwrap();let read=read_slot_state(d.path());
  assert_eq!((read.colour_correction_gba,read.colour_correction_gb,read.colour_correction_gbc),(s.colour_correction_gba,s.colour_correction_gb,s.colour_correction_gbc));
 }
}
#[test]
fn gb_specific_correction_does_not_implicitly_enable_gbc(){
 let d=common::tmp_root_with_carts(&[]);
 std::fs::write(d.path().join("Config/slot.state"),"cart=\nbrightness=5\nblue_light=0\nvolume=0\nmuted=0\nclock_set=1\nutc_offset_min=480\ncolour_correction_gb=1\n").unwrap();
 let s=read_slot_state(d.path());assert!(s.colour_correction_gb);assert!(!s.colour_correction_gba);assert!(!s.colour_correction_gbc);
}
#[test]
fn in_game_correction_toggle_changes_only_the_playing_platform(){
 for platform in [Platform::Gba,Platform::Gb,Platform::Gbc] {
  let d=match platform {Platform::Gba=>common::tmp_root_with_carts(&["Tetris"]),Platform::Gb=>common::tmp_root_with_gb_carts(&["Tetris"]),Platform::Gbc=>common::tmp_root_with_gbc_carts(&["Tetris"])};
  write_slot_state(d.path(),&SlotState{clock_set:true,cart:Some("Tetris".into()),cart_platform:Some(platform),..Default::default()}).unwrap();
  let mut a=App::boot(d.path());a.set_platform(platform);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();for _ in 0..120 {a.update(1.0/60.0);}
  a.apply(Action::ColourCorrectionToggle);let s=read_slot_state(d.path());
  assert_eq!(s.colour_correction_gba,platform==Platform::Gba);assert_eq!(s.colour_correction_gb,platform==Platform::Gb);assert_eq!(s.colour_correction_gbc,platform==Platform::Gbc);
  a.apply(Action::ColourCorrectionToggle);let s=read_slot_state(d.path());assert!(!s.colour_correction_gba&&!s.colour_correction_gb&&!s.colour_correction_gbc);
 }
}
