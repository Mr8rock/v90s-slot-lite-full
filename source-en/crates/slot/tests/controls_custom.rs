mod common;
use slot::app::{App,Phase};
use slot::controls::{Controls,Function as F,Chord,Prefix as P,KEYS};
use slot::session::Session;
use slot_input::{Action,Btn,RawEvent};
use slot_store::{ButtonLayout,SlotState,write_slot_state};
use slot_ui::QuickRow;
fn key(a:&mut App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
fn root()->tempfile::TempDir {common::tmp_root_with_carts(&["Emerald","Fusion"])}
fn open(a:&mut App){a.apply(Action::QuickMenu);for _ in 0..3{key(a,Btn::Down);}key(a,Btn::A);assert_eq!(a.utility,Some((4,0)));}
fn playing(c: Controls) -> (Session, tempfile::TempDir, u64) {
    let d = root();
    c.write(d.path()).unwrap();
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            cart: Some("Emerald".into()),
            ..Default::default()
        },
    )
    .unwrap();
    let mut s = Session::boot_with(
        d.path().to_path_buf(),
        Box::new(slot::audio::StubSink::draining()),
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut now = 0;
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(std::time::Instant::now() < deadline);
        now += 17;
        s.feed([], now);
        s.update(0.017);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    (s, d, now)
}
#[test]
fn real_session_maps_ab_and_lr_and_menu_navigation_stays_physical() {
    let mut c = Controls::default();
    c.game = true;
    c.configured = true;
    c.mapping[4] = Some(Btn::B);
    c.mapping[6] = Some(Btn::L1);
    c.mapping[10] = Some(Btn::L1);
    let (mut s, _d, mut now) = playing(c);
    let bit = slot_retro::ButtonMask::B;
    now += 20;
    s.feed([RawEvent::Down(Btn::A)], now);
    assert_eq!(s.emu().unwrap().input().0 & bit, bit);
    s.feed([RawEvent::Up(Btn::A)], now + 10);
    assert_eq!(s.emu().unwrap().input().0 & bit, 0);
    s.feed([RawEvent::Down(Btn::X), RawEvent::Down(Btn::L2)], now + 30);
    let l = slot_retro::ButtonMask::L;
    assert_eq!(s.emu().unwrap().input().0 & l, l);
    s.feed([RawEvent::Up(Btn::X)], now + 40);
    assert_eq!(s.emu().unwrap().input().0 & l, l);
    s.feed([RawEvent::Up(Btn::L2)], now + 50);
    assert_eq!(s.emu().unwrap().input().0 & l, 0);
    s.feed([RawEvent::Down(Btn::Menu)], now + 100);
    s.feed([RawEvent::Up(Btn::Menu)], now + 130);
    assert_eq!(s.app().in_game_menu(), Some(QuickRow::States));
    s.feed([RawEvent::Down(Btn::A), RawEvent::Up(Btn::A)], now + 160);
    assert_eq!(s.app().utility.unwrap().0, 3);
    assert_eq!(s.emu().unwrap().input().0, 0);
}

#[test]
fn root_has_presets_and_game_mapping_but_no_faq_or_shortcut_editor(){
 let d=root();let mut a=common::boot(d.path());open(&mut a);
 let(_,rows,_)=a.utility_text().unwrap();assert_eq!(rows.len(),4);
 assert_eq!(rows[0],"按键预设：无");assert!(rows[1].starts_with("游戏内自定义按键"));
 assert!(!rows.iter().any(|s|s.contains("相关问题")||s.contains("功能快捷键")));
}
#[test]
fn each_active_preset_blocks_the_editor_with_the_exact_modal_message(){
 let d=root();let mut a=common::boot(d.path());open(&mut a);
 for expected in [ButtonLayout::SwapShoulders,ButtonLayout::XyShoulders,ButtonLayout::Both] {
  key(&mut a,Btn::Right);assert_eq!(a.button_layout(),expected);key(&mut a,Btn::Down);key(&mut a,Btn::A);
  let(title,rows,_)=a.utility_text().unwrap();assert_eq!(title,"提示");assert_eq!(rows,vec!["请将按键预设设置为无"]);
  assert!(!a.controls().game);key(&mut a,Btn::A);assert_eq!(a.utility,Some((4,1)));key(&mut a,Btn::Up);
 }
 key(&mut a,Btn::Right);assert_eq!(a.button_layout(),ButtonLayout::Off);key(&mut a,Btn::Down);key(&mut a,Btn::A);assert_eq!(a.utility,Some((6,0)));
}
#[test]
fn mapping_editor_saves_and_menus_keep_physical_ab(){
 let d=root();let mut a=common::boot(d.path());open(&mut a);key(&mut a,Btn::Down);key(&mut a,Btn::A);key(&mut a,Btn::Down);key(&mut a,Btn::A);
 assert!(a.controls().game);assert!(!a.turbo());a.utility=Some((6,6));key(&mut a,Btn::A);assert_eq!(a.utility.unwrap().0,8);
 a.utility=Some((8,6));key(&mut a,Btn::A);assert_eq!(a.controls().mapping[4],Some(Btn::B));
 assert_eq!(Controls::read(d.path()).unwrap().mapping[4],Some(Btn::B));key(&mut a,Btn::B);assert_eq!(a.utility,Some((4,1)));
 a.utility=Some((4,3));key(&mut a,Btn::A);assert_eq!(a.controls(),&Controls::default());
}
#[test]
fn old_shortcuts_are_ignored_and_not_written_back_but_game_mapping_survives(){
 let c=Controls::parse("version=1\nshortcuts=1\ngame=1\nconfigured=1\nshortcut.fast=L2\nshortcut.save=not-a-valid-chord\nmap.A=B\nmap.L2=L1\n").unwrap();
 assert!(c.game);assert_eq!(c.mapping[4],Some(Btn::B));assert_eq!(c.mapping[10],Some(Btn::L1));
 assert_eq!(c.bindings,Controls::default().bindings);assert_eq!(c.bindings[F::Fast.index()],Some(Chord::new(P::Menu,Btn::R2)));
 let text=c.encode();assert!(!text.contains("shortcut"));assert_eq!(Controls::parse(&text).unwrap(),c);
 let c=Controls::parse("version=1\nshortcuts=1\nshortcut.fast=L2\n").unwrap();assert!(!c.shortcuts&&!c.game);
}
#[test]
fn enabling_a_preset_disables_mapping_but_preserves_its_values(){
 let d=root();let mut a=common::boot(d.path());let mut c=Controls::default();c.game=true;c.configured=true;c.mapping[4]=Some(Btn::B);assert!(a.save_controls(c));
 open(&mut a);key(&mut a,Btn::Right);assert_eq!(a.button_layout(),ButtonLayout::SwapShoulders);assert!(!a.controls().game);
 assert_eq!(a.controls().mapping[4],Some(Btn::B));let a=App::boot(d.path());assert!(!a.controls().game);assert_eq!(a.button_layout(),ButtonLayout::SwapShoulders);
}
#[test]
fn boot_keeps_existing_preset_and_pauses_conflicting_legacy_mapping(){
 let d=root();let mut c=Controls::default();c.game=true;c.configured=true;c.mapping[6]=Some(Btn::L1);c.write(d.path()).unwrap();
 write_slot_state(d.path(),&SlotState{clock_set:true,button_layout:ButtonLayout::Both,..Default::default()}).unwrap();
 let a=App::boot(d.path());assert_eq!(a.button_layout(),ButtonLayout::Both);assert!(!a.controls().game);assert_eq!(a.controls().mapping[6],Some(Btn::L1));
 assert_eq!(KEYS.iter().position(|b|*b==Btn::Menu),None);
}
#[test]
fn fixed_m_combos_still_work_while_custom_game_keys_are_enabled(){
 let mut c=Controls::default();c.game=true;let(mut s,_d,now)=playing(c);
 s.feed([RawEvent::Down(Btn::Menu)],now+20);s.feed([RawEvent::Down(Btn::Start)],now+40);s.feed([],now+1200);
 assert_eq!(s.app().utility.unwrap().0,2);assert_eq!(s.emu().unwrap().input().0,0);
 s.feed([RawEvent::Up(Btn::Start),RawEvent::Up(Btn::Menu)],now+1250);assert_eq!(s.app().utility.unwrap().0,2);
}
#[test]
fn failed_write_does_not_change_active_game_mapping(){
 let d=root();let mut a=common::boot(d.path());std::fs::create_dir(d.path().join(Controls::FILE)).unwrap();
 let mut c=Controls::default();c.game=true;assert!(!a.save_controls(c));assert!(!a.controls().game);
}
