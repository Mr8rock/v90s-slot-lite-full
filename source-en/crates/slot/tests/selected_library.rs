mod common;
use slot::app::App;
use slot_input::{Action, Btn};
use slot_ui::QuickRow;

fn press(app: &mut App, btn: Btn) {
    app.apply(Action::GbaDown(btn));
    app.apply(Action::GbaUp(btn));
}
fn find(app: &mut App, row: QuickRow) {
    for _ in 0..24 {
        if app.quick_menu() == Some(row) {
            return;
        }
        press(app, Btn::Down);
    }
    panic!("missing row {row:?}");
}
#[test]
fn create_cross_platform_group_edit_and_reload() {
    let card = common::tmp_root_with_carts(&["Red", "Blue"]);
    std::fs::write(card.path().join("Games/GB/Pinball.gb"), [0; 512]).unwrap();
    let mut app = common::boot(card.path());
    app.apply(Action::QuickMenu);
    find(&mut app, QuickRow::Collections);
    press(&mut app, Btn::A);
    press(&mut app, Btn::A); // new group
    press(&mut app, Btn::A); // accept name
    press(&mut app, Btn::A); // batch picker
    for _ in 0..3 {
        press(&mut app, Btn::Down);
        press(&mut app, Btn::A);
    }
    press(&mut app, Btn::Down);
    press(&mut app, Btn::A); // commit
    let groups = slot_store::collections::read_collections(card.path());
    assert_eq!(groups[0].games.len(), 3);
    assert!(groups[0]
        .games
        .iter()
        .any(|g| g.platform == slot_store::Platform::Gb));
    press(&mut app, Btn::Down);
    press(&mut app, Btn::Down);
    press(&mut app, Btn::A);
    press(&mut app, Btn::Right);
    let edited = slot_store::collections::read_collections(card.path());
    assert_eq!(groups[0].games[0], edited[0].games[1]);
    press(&mut app, Btn::B);
    press(&mut app, Btn::Up);
    press(&mut app, Btn::Up);
    press(&mut app, Btn::A);
    assert_eq!(app.selected_stem(), Some(edited[0].games[0].stem.as_str()));
}
#[test]
fn font_choice_survives_boot_and_both_fonts_have_chinese() {
    let card = common::tmp_root_with_carts(&["Red", "Blue"]);
    let mut app = common::boot(card.path());
    app.apply(Action::QuickMenu);
    find(&mut app, QuickRow::General);
    press(&mut app, Btn::A);
    find(&mut app, QuickRow::InterfaceFont);
    press(&mut app, Btn::A);
    press(&mut app, Btn::Down);
    press(&mut app, Btn::A);
    assert!(slot_ui::text::rounded_config(card.path()));
    let fonts = [false, true].map(|r| slot_ui::text::style_font(r).unwrap());
    for font in fonts {
        for ch in "游戏方正圆体宝可梦".chars() {
            assert_ne!(font.lookup_glyph_index(ch), 0);
        }
    }
    assert_ne!(
        fonts[0].rasterize('梦', 30.).1,
        fonts[1].rasterize('梦', 30.).1
    );
}

#[test]
fn punctuation_does_not_alias_another_games_progress() {
    use slot::{persist, save_backup};
    use slot_store::{Core::Mgba, Platform::Gba};
    let card = common::tmp_root_with_carts(&["Game", "Game ", "Game."]);
    for (i, stem) in ["Game", "Game ", "Game."].into_iter().enumerate() {
        for v in [20 + i as u8, 30 + i as u8] {
            persist::flush(card.path(), Gba, Mgba, stem, Some(&[v; 12]), Some(&[v; 16])).unwrap();
        }
    }
    for (i, stem) in ["Game", "Game ", "Game."].into_iter().enumerate() {
        assert_eq!(
            persist::read_resume(card.path(), Gba, Mgba, stem).unwrap(),
            Some(vec![30 + i as u8; 12])
        );
        assert_eq!(
            persist::read_sav(card.path(), Gba, stem).unwrap(),
            Some(vec![30 + i as u8; 16])
        );
        assert_eq!(
            save_backup::previous(card.path(), Gba, Mgba, stem)
                .unwrap()
                .unwrap()
                .sav,
            Some(vec![20 + i as u8; 16])
        );
    }
}

#[test]
fn every_menu_row_and_value_indexes_its_own_texture() {
    for (i, r) in QuickRow::ALL.iter().enumerate() {
        assert_eq!(i, r.index(), "{r:?}");
    }
    for (i, v) in slot_ui::QuickValue::ALL.iter().enumerate() {
        assert_eq!(i, v.index(), "{v:?}");
    }
}
