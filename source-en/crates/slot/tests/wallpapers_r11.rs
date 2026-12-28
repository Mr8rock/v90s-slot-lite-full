mod common;
use slot_input::{Action,Btn};
use slot_store::{WallpaperPick,read_slot_state};
use slot_ui::{default_background,blur_background,wallpaper_face};
fn key(a:&mut slot::app::App,b:Btn){a.apply(Action::GbaDown(b));a.apply(Action::GbaUp(b));}
#[test]
fn new_wallpapers_decode_and_default_is_obsidian_slot(){
 let dir=common::repo_root().join("card/Wallpapers");let names=slot::wallpaper::list(&common::repo_root().join("card"));assert_eq!(names.len(),8);
 for name in names {assert_eq!(wallpaper_face(&dir.join(name),720,480).unwrap().len(),720*480*4);}
 let expected=wallpaper_face(&dir.join("10-曜石插槽.png"),720,480).unwrap();assert_eq!(default_background().unwrap(),expected);
 let blur=blur_background().unwrap();assert_eq!(blur.len(),expected.len());assert_ne!(blur,expected);assert!(blur.chunks_exact(4).all(|p|p[3]==255));
}
#[test]
fn new_wallpapers_can_be_selected_and_remembered(){
 let d=common::tmp_root_with_carts(&["Emerald","Fusion"]);
 for entry in std::fs::read_dir(common::repo_root().join("card/Wallpapers")).unwrap(){let p=entry.unwrap().path();std::fs::copy(&p,d.path().join("Wallpapers").join(p.file_name().unwrap())).unwrap();}
 let mut a=common::boot(d.path());assert_eq!(a.resolved_wallpaper(),WallpaperPick::Default);
 assert_eq!(a.shown_wallpaper().as_deref(), Some("10-曜石插槽.png"));
 a.apply(Action::QuickMenu);key(&mut a,Btn::A);key(&mut a,Btn::Down);assert_eq!(a.quick_menu(),Some(slot_ui::QuickRow::Wallpaper));
 key(&mut a,Btn::Right);assert_eq!(a.resolved_wallpaper(),WallpaperPick::Blur);
 for name in a.wallpaper_files() {key(&mut a,Btn::Right);assert_eq!(a.shown_wallpaper(),Some(name.clone()));assert_eq!(read_slot_state(d.path()).wallpaper,WallpaperPick::File(name));}
}
