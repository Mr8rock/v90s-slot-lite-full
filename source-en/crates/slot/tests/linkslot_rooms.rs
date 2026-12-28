mod common;
use slot::{app::Phase, session::Session};
use slot_input::{Action, Btn};
use slot_store::{Core, SlotState};
use std::time::{Duration, Instant};

fn session() -> (tempfile::TempDir, Session) {
    let d = common::tmp_root_with_carts(&["Emerald", "Fire"]);
    for (stem, title, code) in [
        ("Emerald", "POKEMON EMER", "BPEE"),
        ("Fire", "POKEMON FIRE", "BPRE"),
    ] {
        common::write_hack_header(&d, stem, title, code);
        slot_store::write_selected_core(d.path(), stem, Core::Gpsp).unwrap();
    }
    slot_store::write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Emerald".into()),
            clock_set: true,
            ..Default::default()
        },
    )
    .unwrap();
    let s = Session::boot(d.path().into());
    (d, s)
}

fn until(host: &mut Session, guest: &mut Session, test: impl Fn(&Session, &Session) -> bool) {
    let start = Instant::now();
    loop {
        host.update(1.0 / 60.0);
        guest.update(1.0 / 60.0);
        if test(host, guest) {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(12),
            "timed out host={:?} {:?} {:?} {:?}, guest={:?} {:?} {:?} {:?}",
            host.app().phase(),
            host.app().game_menu(),
            host.app().utility,
            host.app().link_badge(),
            guest.app().phase(),
            guest.app().game_menu(),
            guest.app().utility,
            guest.app().link_badge()
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
#[test]
fn hosted_cartridge_invitation_changes_both_running_games_and_pairs_again() {
    std::env::set_var("SLOT_LINK_PORT", common::free_port().to_string());
    let (_d, mut host) = session();
    let (_e, mut guest) = session();
    until(&mut host, &mut guest, |a, b| {
        matches!(a.app().phase(), Phase::Playing { .. })
            && matches!(b.app().phase(), Phase::Playing { .. })
    });
    host.app_mut().apply(Action::GameMenu);
    guest.app_mut().apply(Action::GameMenu);
    guest.app_mut().apply(Action::GbaDown(Btn::Right));
    host.app_mut().apply(Action::GbaDown(Btn::A));
    guest.app_mut().apply(Action::GbaDown(Btn::A));
    until(&mut host, &mut guest, |a, b| {
        a.app().link_client_id() == Some(0) && b.app().link_client_id() == Some(1)
    });
    // Enter the same room administration panel as M > 联机.
    host.app_mut().utility = Some((8, 2));
    host.app_mut().apply(Action::GbaDown(Btn::A));
    let rows = host.app().utility_text().expect("host's game list").1;
    let next = rows.iter().position(|s| s.contains("Fire")).unwrap();
    host.app_mut().utility = Some((6, next));
    host.app_mut().apply(Action::GbaDown(Btn::A));
    until(&mut host, &mut guest, |_, b| {
        matches!(b.app().utility, Some((10, _)))
    });
    assert!(guest.app().utility_text().unwrap().0.contains("Fire"));
    guest.app_mut().apply(Action::GbaDown(Btn::Down));
    guest.app_mut().apply(Action::GbaDown(Btn::A));
    until(&mut host, &mut guest, |a, b| {
        a.app().link_client_id() == Some(0) && b.app().link_client_id() == Some(1)
    });
    for s in [&host, &guest] {
        assert!(matches!(s.app().phase(),Phase::Playing{cart} if cart=="Fire"));
    }
}
