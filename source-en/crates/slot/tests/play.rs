mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{boot, tmp_root_with_carts};
use slot::app::Phase;
use slot::persist;
use slot::session::Session;
use slot_input::{Action, Btn, RawEvent};
use slot_store::{write_slot_state, Core, Platform, SlotState, StateRing};

#[test]
fn intro_menu_cycles_and_remembers_the_choice_on_an_old_card() {
    use slot_ui::{QuickRow, QuickValue};

    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    common::clocked(d.path());
    let file = d.path().join("Config/slot.state");
    let contents = std::fs::read_to_string(&file).unwrap();
    let old = contents.lines().filter(|line| !line.starts_with("intro_mode=")).collect::<Vec<_>>().join("\n");
    std::fs::write(file, old).unwrap();
    let mut app = slot::app::App::boot(d.path());
    assert_eq!(app.quick_value(QuickRow::IntroMode), Some(QuickValue::IntroAlways));
    app.apply(Action::QuickMenu);
    for btn in [Btn::Down, Btn::A, Btn::A, Btn::Down, Btn::Down] {
        app.apply(Action::GbaDown(btn));
    }
    assert!(matches!(app.phase(), Phase::QuickMenu { row: QuickRow::IntroMode }));
    for (btn, expected) in [(Btn::Right, QuickValue::IntroOff), (Btn::Right, QuickValue::IntroNoState),
        (Btn::Right, QuickValue::IntroAlways), (Btn::Left, QuickValue::IntroNoState)] {
        app.apply(Action::GbaDown(btn));
        assert_eq!(app.quick_value(QuickRow::IntroMode), Some(expected));
    }
    app.flush_state();
    let reopened = slot::app::App::boot(d.path());
    assert_eq!(reopened.quick_value(QuickRow::IntroMode), Some(QuickValue::IntroNoState));
}

#[test]
fn intro_playback_uses_the_result_of_loading_the_state() {
    use slot_store::IntroMode;
    for (mode, state_kind, hold, auto_load, movie) in [
        (IntroMode::NoState, "none", false, true, true),
        (IntroMode::NoState, "valid", false, true, false),
        (IntroMode::NoState, "invalid", false, true, true),
        (IntroMode::NoState, "valid", false, false, true),
        (IntroMode::NoState, "valid", true, true, true),
        (IntroMode::Off, "none", true, true, false),
        (IntroMode::Always, "valid", false, true, true),
    ] {
        let d = common::tmp_root_with_real_carts(&["Emerald", "Fusion"]);
        write_slot_state(d.path(), &SlotState { clock_set: true, auto_load, intro_mode: mode, ..Default::default() }).unwrap();
        {
            let mut opened = slot::core::open_core(d.path(), Core::Mgba, Platform::Gba, "none", false, None, None);
            opened.core.load(&d.path().join("Games/GBA/Emerald.gba")).unwrap();
            opened.core.run_frame(slot_retro::ButtonMask(0));
            if let Some(sav) = opened.core.save_ram() {
                persist::write_sav(d.path(), Platform::Gba, "Emerald", &sav).unwrap();
            }
            let state = match state_kind {
                "valid" => Some(opened.core.serialize().unwrap()),
                "invalid" => Some(vec![1; 3]),
                _ => None,
            };
            if let Some(state) = state {
                StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald").write_resume(&state).unwrap();
            }
        }
        let mut session = Session::boot(d.path().into());
        session.feed([RawEvent::Down(Btn::A)], 0);
        if hold { session.update(0.51); }
        session.feed([RawEvent::Up(Btn::A)], 520);
        session.update(0.001);
        let deadline = Instant::now() + Duration::from_secs(5);
        while session.core_settling() {
            assert!(Instant::now() < deadline);
            session.update(0.);
            std::thread::sleep(Duration::from_millis(1));
        }
        for _ in 0..100 { session.update(1./60.); }
        assert_eq!(matches!(session.app().phase(), Phase::Inserting { show_intro: true, .. }), movie,
            "{mode:?}, state {state_kind}, hold {hold}, auto_load {auto_load}");
        for _ in 0..320 { session.update(1./60.); }
        assert!(matches!(session.app().phase(), Phase::Playing { .. }));
    }
}

#[test]
fn a_tap_resumes_and_a_hold_starts_clean() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald")
        .write_resume(&[7u8; 64])
        .unwrap();

    let mut tap = boot(d.path());
    tap.apply_at(Action::GbaDown(Btn::A), 0);
    tap.apply_at(Action::GbaUp(Btn::A), 120);
    assert!(
        matches!(tap.phase(), Phase::Inserting { .. }),
        "a tap did not put the cart in: {:?}",
        tap.phase()
    );
    assert!(!tap.starting_clean(), "a tap threw the state away");

    let mut hold = boot(d.path());
    hold.apply_at(Action::GbaDown(Btn::A), 0);
    hold.tick_ms(500);
    assert!(hold.starting_clean(), "holding A still resumed");
}

#[test]
fn auto_load_alone_decides_whether_a_tap_resumes() {
    for (auto_load, eject_save) in [(false, true), (true, false)] {
        let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
        StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald")
            .write_resume(&[7u8; 64])
            .unwrap();
        let s = SlotState {
            clock_set: true,
            auto_load,
            eject_save,
            ..SlotState::default()
        };
        write_slot_state(d.path(), &s).unwrap();
        let mut a = boot(d.path());
        a.apply_at(Action::GbaDown(Btn::A), 0);
        a.apply_at(Action::GbaUp(Btn::A), 120);
        assert_eq!(
            a.starting_clean(),
            !auto_load,
            "auto_load {auto_load} eject_save {eject_save}"
        );
    }
}

#[test]
fn a_clean_start_leaves_the_state_on_disk() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let r = StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald");
    r.write_resume(&[7u8; 64]).unwrap();
    let mut a = boot(d.path());
    a.apply_at(Action::GbaDown(Btn::A), 0);
    a.tick_ms(500);
    assert_eq!(
        r.read_resume().unwrap(),
        Some(vec![7u8; 64]),
        "the state was deleted"
    );
}

#[test]
fn the_clean_start_fires_on_the_threshold_not_the_release() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = boot(d.path());
    a.apply_at(Action::GbaDown(Btn::A), 0);
    a.tick_ms(499);
    assert!(matches!(a.phase(), Phase::Shelf), "it seated early");
    a.tick_ms(500);
    assert!(
        matches!(a.phase(), Phase::Inserting { .. }),
        "nothing happened on the hold: {:?}",
        a.phase()
    );
}

#[test]
fn the_release_after_a_hold_is_not_another_press() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = boot(d.path());
    a.apply_at(Action::GbaDown(Btn::A), 0);
    a.tick_ms(500);
    a.apply_at(Action::GbaUp(Btn::A), 700);
    assert!(a.starting_clean(), "the release resumed the cart after all");
}

fn counter_after(root: &Path, hold: bool) -> u64 {
    common::clocked(root);
    let mut s = Session::boot(root.to_path_buf());
    s.feed([RawEvent::Down(Btn::A)], 16);
    if !hold {
        s.feed([RawEvent::Up(Btn::A)], 32);
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    s.app_mut().tick_ms(300_000);
    s.app_mut().settle_saves();
    let state = persist::read_resume(root, Platform::Gba, Core::Mgba, "Emerald")
        .unwrap()
        .expect("nothing was flushed");
    u64::from_le_bytes(state.try_into().expect("the mock's state is 8 bytes"))
}

#[test]
fn a_hold_hands_the_core_no_state_and_a_tap_hands_it_the_resume() {
    let tapped = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let held = tmp_root_with_carts(&["Emerald", "Fusion"]);
    for d in [&tapped, &held] {
        persist::flush(
            d.path(),
            Platform::Gba,
            Core::Mgba,
            "Emerald",
            Some(&500_000u64.to_le_bytes()),
            None,
        )
        .unwrap();
    }
    assert!(
        counter_after(tapped.path(), false) >= 500_000,
        "a tap started the cart cold"
    );
    assert!(
        counter_after(held.path(), true) < 500_000,
        "a hold resumed the state it was meant to skip"
    );
}

#[test]
fn a_game_left_running_starts_loading_before_the_first_frame() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    slot_store::write_slot_state(
        d.path(),
        &slot_store::SlotState {
            cart: Some("Emerald".into()),
            cart_platform: Some(Platform::Gba),
            clock_set: true,
            utc_offset_min: 0,
            ..Default::default()
        },
    )
    .unwrap();

    let s = Session::boot(d.path().to_path_buf());
    assert!(
        matches!(s.app().phase(), Phase::Inserting { resumed: true, .. }),
        "the game was not put back in the slot: {:?}",
        s.app().phase()
    );
    assert!(
        s.has_core(),
        "the core waited for the first update, so a cold boot sat idle on the slot"
    );
}

#[test]
fn an_empty_slot_loads_no_core_at_boot() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    common::clocked(d.path());
    let s = Session::boot(d.path().to_path_buf());
    assert!(matches!(s.app().phase(), Phase::Shelf));
    assert!(!s.has_core(), "a core opened with nothing in the slot");
}

#[cfg(unix)]
#[test]
fn a_save_the_card_cannot_read_is_never_replaced_with_a_blank_one() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp_root_with_carts(&["Emerald"]);
    let root = d.path();
    common::clocked(root);
    let sav = root.join("Saves/GBA/Emerald.sav");
    std::fs::create_dir_all(sav.parent().unwrap()).unwrap();
    std::fs::write(&sav, b"the player's real save").unwrap();
    std::fs::set_permissions(&sav, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&sav).is_ok() {
        return;
    }

    let mut s = Session::boot(root.to_path_buf());
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    s.app_mut().tick_ms(60_000);
    s.app_mut().settle_saves();

    std::fs::set_permissions(&sav, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        std::fs::read(&sav).unwrap(),
        b"the player's real save",
        "a save that failed to read was replaced by the blank one the game booted with"
    );
}
