use slot::app::App;
use slot_store::{BezelPick, Platform, SlotState, write_slot_state};
use slot_ui::QuickRow;
use std::fs;

#[test]
fn tv_menus_pick_platform_files_and_restore_separate_settings() {
    let dir=tempfile::tempdir().unwrap();
    let root=dir.path();
    fs::create_dir(root.join("Config")).unwrap();
    let mut state=SlotState::default();
    for (platform, labels) in [("FC",["FC 米白酒红","NES 前置卡仓"]),("SFC",["SFC 黑白银灰","SNES 紫灰滑键"])] {
        let folder=root.join("Bezels").join(platform);
        fs::create_dir_all(&folder).unwrap();
        for name in labels {fs::write(folder.join(format!("{name}.png")),[]).unwrap();}
    }
    state.bezel_fc=BezelPick::File("NES 前置卡仓.png".into());
    state.bezel_sfc=BezelPick::File("SFC 黑白银灰.png".into());
    write_slot_state(root,&state).unwrap();
    let mut app=App::boot(root);
    for (sys,want) in [(Platform::Fc,state.bezel_fc),(Platform::Sfc,state.bezel_sfc)] {
        app.set_platform(sys);
        assert!(!app.in_game_hidden().contains(&QuickRow::Bezel));
        assert_eq!(app.bezel_files(sys).len(),2);
        assert_eq!(app.resolved_bezel(sys),want);
    }
}
