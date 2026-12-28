mod common;
use common::{tmp_root_with_carts,write_gb_cart};
use slot::app::App;
use slot_input::{Action,Btn,Gestures,RawEvent};
use slot_store::{SlotState,Platform,Recent,write_slot_state,read_slot_state};
use slot_ui::Toast;

fn press(a:&mut App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn card() -> tempfile::TempDir {
 let d=tmp_root_with_carts(&["Emerald","Fusion"]);write_gb_cart(&d,"Tetris","TETRIS");
 let mut rom=vec![0u8;0x150];rom[0x143]=0x80;std::fs::write(d.path().join("Games/GBC/Zelda.gbc"),rom).unwrap();d
}
fn configured(d:&tempfile::TempDir,show_recents:bool){
 write_slot_state(d.path(),&SlotState{clock_set:true,show_recents,
  favorites:vec![Recent{platform:Platform::Gbc,stem:"Zelda".into()}],
  recents:vec![Recent{platform:Platform::Gba,stem:"Fusion".into()}],..Default::default()}).unwrap();
}

#[test]
fn platform_shoulders_never_visit_special_shelves_and_work_from_them() {
 let d=card();configured(&d,false);let mut a=App::boot(d.path());
 for name in ["Game Boy","Game Boy Color","Game Boy Advance","Game Boy","Game Boy Color"] {
  press(&mut a,Btn::R1);assert_eq!(a.shelf_platform_name(),Some(name));
 }
 for name in ["Game Boy","Game Boy Advance","Game Boy Color"] {
  press(&mut a,Btn::L1);assert_eq!(a.shelf_platform_name(),Some(name));
 }
 press(&mut a,Btn::L2);assert_eq!(a.shelf_platform_name(),Some("收藏夹"));
 press(&mut a,Btn::R1);assert_eq!(a.shelf_platform_name(),Some("Game Boy Advance"));
 press(&mut a,Btn::L2);press(&mut a,Btn::L1);assert_eq!(a.shelf_platform_name(),Some("Game Boy"));
}

#[test]
fn back_shoulders_open_favorites_and_recents_and_enable_hidden_recents() {
 let d=card();configured(&d,false);let mut a=App::boot(d.path());
 for _ in 0..3 {
  press(&mut a,Btn::L2);assert_eq!(a.shelf_platform_name(),Some("收藏夹"));assert_eq!(a.selected_stem(),Some("Zelda"));
  press(&mut a,Btn::R2);assert_eq!(a.shelf_platform_name(),Some("最近游玩"));assert_eq!(a.selected_stem(),Some("Fusion"));
 }
 assert!(read_slot_state(d.path()).show_recents);
 press(&mut a,Btn::R1);assert_eq!(a.shelf_platform_name(),Some("Game Boy"));
}

#[test]
fn empty_special_shelves_give_a_hint_and_skip_missing_platforms() {
 let d=tmp_root_with_carts(&["Emerald","Fusion"]);
 write_slot_state(d.path(),&SlotState{clock_set:true,..Default::default()}).unwrap();let mut a=App::boot(d.path());
 press(&mut a,Btn::L2);assert_eq!(a.toast(),Some(Toast::NoFavorites));assert_eq!(a.selected_stem(),Some("Emerald"));
 press(&mut a,Btn::R2);assert_eq!(a.toast(),Some(Toast::NoRecents));assert_eq!(a.selected_stem(),Some("Emerald"));
 press(&mut a,Btn::Y);press(&mut a,Btn::L2);assert_eq!(a.shelf_platform_name(),Some("收藏夹"));
 press(&mut a,Btn::R1);assert_eq!(a.shelf_platform_name(),Some("Game Boy Advance"));
 press(&mut a,Btn::L1);assert_eq!(a.shelf_platform_name(),Some("Game Boy Advance"));
}

#[test]
fn shelf_shoulders_do_not_latch_fast_forward_and_releases_survive_context_changes() {
 let mut g=Gestures::new();g.set_shelf_navigation(true);
 for t in [0,100,200] {assert_eq!(g.feed(RawEvent::Down(Btn::R2),t),vec![Action::GbaDown(Btn::R2)]);assert_eq!(g.feed(RawEvent::Up(Btn::R2),t+30),vec![Action::GbaUp(Btn::R2)]);assert!(!g.ff_latched());}
 assert_eq!(g.feed(RawEvent::Down(Btn::L2),300),vec![Action::GbaDown(Btn::L2)]);
 g.set_shelf_navigation(false);assert_eq!(g.feed(RawEvent::Up(Btn::L2),330),vec![Action::GbaUp(Btn::L2)]);
 assert_eq!(g.feed(RawEvent::Down(Btn::L2),400),vec![Action::RewindStart]);assert_eq!(g.feed(RawEvent::Up(Btn::L2),430),vec![Action::RewindStop]);
 assert_eq!(g.feed(RawEvent::Down(Btn::R2),500),vec![Action::FfStart]);assert_eq!(g.feed(RawEvent::Up(Btn::R2),530),vec![Action::FfStop]);
}

#[test]
fn select_chords_take_priority_over_shelf_shoulders() {
 let mut g=Gestures::new();g.set_shelf_navigation(true);g.feed(RawEvent::Down(Btn::Select),0);
 assert_eq!(g.feed(RawEvent::Down(Btn::L2),20),vec![Action::PalettePrev]);assert!(g.feed(RawEvent::Up(Btn::L2),40).is_empty());
 assert_eq!(g.feed(RawEvent::Down(Btn::R2),60),vec![Action::PaletteNext]);assert!(g.feed(RawEvent::Up(Btn::R2),80).is_empty());
}

#[test]
fn raw_session_input_uses_new_shortcuts_even_with_combined_game_mapping() {
 let d=card();configured(&d,false);let mut state=read_slot_state(d.path());state.button_layout=slot_store::ButtonLayout::Both;write_slot_state(d.path(),&state).unwrap();
 let mut s=slot::session::Session::boot_with(d.path().to_path_buf(),Box::new(slot::audio::StubSink::draining()));
 for (i,(btn,name)) in [(Btn::L2,"收藏夹"),(Btn::R2,"最近游玩"),(Btn::L2,"收藏夹"),(Btn::R2,"最近游玩"),(Btn::R1,"Game Boy")].into_iter().enumerate(){
  let t=i as u64*100;s.feed([RawEvent::Down(btn),RawEvent::Up(btn)],t);assert_eq!(s.app().shelf_platform_name(),Some(name));
 }
}
