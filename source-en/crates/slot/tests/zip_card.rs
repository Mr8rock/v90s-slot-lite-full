#[test]
#[ignore = "requires card and desktop FC/SFC cores"]
fn scan_and_boot_zip_card() {
    use slot_retro::{ButtonMask, LibretroCore, RetroCore};
    use std::path::PathBuf;
    let card = PathBuf::from(std::env::var_os("SLOT_ZIP_PACK").unwrap());
    let cores = PathBuf::from(std::env::var_os("SLOT_QA").unwrap());
    let isolated = tempfile::tempdir().unwrap();
    let carts = slot_store::scan(&card).unwrap();
    for (platform, core_name) in [(slot_store::Platform::Fc,"fceumm"),(slot_store::Platform::Sfc,"snes9x")] {
        let mut core = LibretroCore::open_with(&cores.join(format!("{core_name}_libretro.dll")), &card.join("BIOS"), isolated.path()).unwrap();
        let mut count=0;
        for cart in carts.iter().filter(|c| c.platform == platform) {
            assert!(cart.label.as_ref().is_some_and(|p|p.file_stem()==cart.rom.file_stem()));
            core.load(&cart.rom).unwrap_or_else(|e| panic!("{}: {e}",cart.stem));
            for _ in 0..3 { core.run_frame(ButtonMask(0)); }
            assert!(!core.video_xrgb8888().is_empty(),"{}",cart.stem);

            count+=1;
        }
        println!("{core_name}: {count} paired games loaded");
        assert!(count>0);
    }
}
