mod common;
use slot::{app::App,video_mode::VideoMode};
use slot_store::{SlotState,Platform,write_slot_state,read_slot_state,ButtonLayout,Controls,GameButton,Binding,Device};
use slot_ui::QuickRow;
use slot_input::{Action,Btn};
#[test]
fn all_lid_settings_including_never_roundtrip_and_legacy_never_migrates() {
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);
 for min in slot_store::LID_OFF_MIN {write_slot_state(d.path(),&SlotState{lid_off_min:Some(min),..Default::default()}).unwrap();assert_eq!(App::boot(d.path()).lid_off_min(),min);}
 let path=d.path().join("Config/slot.state");let text=std::fs::read_to_string(&path).unwrap();let text=text.lines().filter(|l|!l.starts_with("lid_off_min=")).collect::<Vec<_>>().join("\n").replace("lid_minutes=3","lid_minutes=0");std::fs::write(path,text).unwrap();assert_eq!(App::boot(d.path()).lid_off_min(),0);
}
#[test]
fn old_xy_preset_does_not_disable_native_turbo_or_remap_game_buttons() {
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);let mut s=SlotState::default();s.button_layout=ButtonLayout::XyShoulders;s.turbo=true;write_slot_state(d.path(),&s).unwrap();
 let a=App::boot(d.path());assert!(a.turbo());assert_eq!(a.controls(),Controls::default());assert_eq!(a.controls().game(GameButton::L),Binding::plain(Device::L1));assert!(read_slot_state(d.path()).turbo);
}
#[test]
fn gb_and_gbc_keep_original_ratio_and_do_not_reserve_shoulders() {
 for p in [Platform::Gb,Platform::Gbc] {
 let d=if p==Platform::Gb {common::tmp_root_with_gb_carts(&["Tetris"])} else {common::tmp_root_with_gbc_carts(&["Tetris"])};
 write_slot_state(d.path(),&SlotState{cart:Some("Tetris".into()),cart_platform:Some(p),clock_set:true,..Default::default()}).unwrap();
 let mut a=App::boot(d.path());a.set_platform(p);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();for _ in 0..120 {a.update(1./60.);}
 a.set_video_mode(VideoMode::Stretch);assert_eq!(a.source_rect(),[0.,0.,1.,1.]);assert!(a.taken_buttons().is_empty());
 for action in [Action::GbStretch,Action::GbaDown(Btn::L1),Action::GbaDown(Btn::R1)] {a.apply(action);assert_eq!(a.source_rect(),[0.,0.,1.,1.]);}
 assert!(a.in_game_hidden().contains(&QuickRow::Stretch));
 }
}
