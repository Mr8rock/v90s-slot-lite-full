#[test]
#[ignore = "writes console art for release"]
fn console_previews() {
    use std::path::PathBuf;
    use slot_retro::{ButtonMask,LibretroCore,RetroCore};
    let out=PathBuf::from(std::env::var_os("SLOT_PREVIEW").unwrap());
    for (sys,core) in [("FC","fceumm"),("SFC","snes9x")] {
        let rom=PathBuf::from(std::env::var_os(sys).unwrap());
        let dll=PathBuf::from(std::env::var_os("SLOT_QA").unwrap()).join(format!("{core}_libretro.dll"));
        let mut emu=LibretroCore::open(&dll).unwrap();emu.load(&rom).unwrap();
        for _ in 0..480 {emu.run_frame(ButtonMask(0));}
        let size=emu.video_dimensions();
        std::fs::write(out.join(format!("{sys}.png")),slot::thumb::png_sized(emu.video_xrgb8888(),size).unwrap()).unwrap();
        for (ed,w,h) in [("rgsp",720,480),("4x3",640,480),("square",720,720)] {
            let (pw,ph)=if sys=="FC"{(256,240)}else{(256,224)};
            let k=(w/pw).min(h/ph);
            let rgba=slot::bezel::console_border(w,h,((w-k*pw)/2,(h-k*ph)/2,k*pw,k*ph),sys=="FC");
            let mut e=png::Encoder::new(std::fs::File::create(out.join(format!("{ed}-{sys}.png"))).unwrap(),w,h);
            e.set_color(png::ColorType::Rgba);e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&rgba).unwrap();
        }
    }
}
