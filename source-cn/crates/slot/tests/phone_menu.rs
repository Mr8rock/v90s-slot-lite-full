mod common;

use slot::app::App;
use slot_input::{Action, Btn};
use slot_ui::QuickRow;
use std::fs;

fn tap(app: &mut App, key: Btn) {
    app.apply(Action::GbaDown(key));
    app.apply(Action::GbaUp(key));
}

fn open(app: &mut App) {
    app.apply(Action::QuickMenu);
    for _ in QuickRow::MAIN {
        if app.quick_menu() == Some(QuickRow::PhoneTransfer) {
            tap(app, Btn::A);
            return;
        }
        tap(app, Btn::Down);
    }
    panic!("phone transfer row not shown");
}

#[test]
fn home_menu_confirms_both_directions_and_reports_result() {
    let card = common::tmp_root_with_carts(&["Red", "Yellow"]);
    let root = card.path();
    fs::create_dir_all(root.join("Config")).unwrap();
    fs::create_dir_all(root.join("System")).unwrap();
    fs::create_dir_all(root.join("Saves/GBA")).unwrap();
    let local = root.join("Saves/GBA/Red.sav");
    fs::write(&local, [1; 512]).unwrap();
    let mut app = common::boot(root);
    open(&mut app);
    tap(&mut app, Btn::A);
    assert_eq!(app.utility_text().unwrap().2, 0);
    tap(&mut app, Btn::A);
    assert!(!root.join("Transfer").exists());
    tap(&mut app, Btn::A);
    tap(&mut app, Btn::Down);
    tap(&mut app, Btn::A);
    assert!(app.utility_text().unwrap().1[0].contains("已导出"));
    let name = fs::read_dir(root.join("Transfer/GBA"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(name, [2; 512]).unwrap();
    tap(&mut app, Btn::B);
    tap(&mut app, Btn::A);
    tap(&mut app, Btn::Down);
    tap(&mut app, Btn::A);
    tap(&mut app, Btn::A);
    assert_eq!(fs::read(&local).unwrap(), vec![1; 512]);
    tap(&mut app, Btn::Down);
    tap(&mut app, Btn::A);
    tap(&mut app, Btn::Down);
    tap(&mut app, Btn::A);
    assert!(app.utility_text().unwrap().1[0].contains("导入完成"));
    assert_eq!(fs::read(&local).unwrap(), vec![2; 512]);
}

#[test]
fn empty_shelf_never_writes() {
    let card = common::tmp_root_with_carts(&[]);
    let mut app = common::boot(card.path());
    open(&mut app);
    assert!(app.utility_text().unwrap().1[0].contains("先在主页选中"));
    assert!(!card.path().join("Transfer").exists());
}
