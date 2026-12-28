#![cfg(any(feature = "panel-square", feature = "panel-4x3"))]
use slot::app::App;
#[cfg(feature = "panel-square")]
use slot_store::{write_slot_state, GbScale, SlotState};
use slot_store::{BezelPick, Platform};
use slot_ui::{BezelArt, HandheldBezel};

#[cfg(feature = "panel-square")]
#[test]
fn square_profiles_use_the_matching_opening_for_every_console() {
    let mut app = App::new(vec![]);
    app.set_panel((720, 720));
    for (platform, skin) in [
        (Platform::Gb, HandheldBezel::SquareGb),
        (Platform::Gbc, HandheldBezel::SquareGbc),
        (Platform::Gba, HandheldBezel::SquareGba),
    ] {
        app.set_platform(platform);
        assert_eq!(app.resolved_bezel(platform), BezelPick::Default);
        assert_eq!(app.bezel_art(), BezelArt::Handheld(skin));
        assert_eq!(app.game_layout(), skin.layout());
    }
    let dir = tempfile::tempdir().unwrap();
    slot::root::ensure(dir.path());
    let mut settings = SlotState::default();
    settings.scale_gbc = GbScale::Fit;
    settings.bezel_gb = BezelPick::None;
    write_slot_state(dir.path(), &settings).unwrap();
    let mut app = App::boot(dir.path());
    app.set_panel((720, 720));
    app.set_platform(Platform::Gb);
    assert_eq!(app.resolved_bezel(Platform::Gb), BezelPick::None);
    app.set_platform(Platform::Gbc);
    assert_eq!(app.game_layout(), HandheldBezel::SquareGbcFit.layout());
}

#[cfg(feature = "panel-4x3")]
#[test]
fn landscape_edition_accepts_existing_card_defaults() {
    let mut app = App::new(vec![]);
    app.set_panel((640, 480));
    for (platform, skin) in [
        (Platform::Gb, HandheldBezel::VerticalGb),
        (Platform::Gbc, HandheldBezel::VerticalGbc),
        (Platform::Gba, HandheldBezel::VerticalGba),
    ] {
        app.set_platform(platform);
        assert_eq!(app.resolved_bezel(platform), BezelPick::Default);
        assert_eq!(app.bezel_art(), BezelArt::Handheld(skin));
        assert_eq!(app.game_layout(), skin.layout());
        assert!(!app.sp_frame());
    }
}
