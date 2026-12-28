#[test]
fn console_shells() {
    if std::env::var_os("SLOT_PREVIEW").is_none() { return; }
    use slot_store::{Cart, Platform};
    for (key, platform) in [("FC", Platform::Fc), ("SFC", Platform::Sfc)] {
        let label=std::path::PathBuf::from(std::env::var_os(key).unwrap());
        let cart=Cart {platform, stem:"test".into(), rom:label.clone(), label:Some(label), title:String::new(),code:String::new(),shell:None};
        let face=slot_ui::cart_face(&cart);
        assert_eq!(face.rgba[3],0);
        let out=std::path::PathBuf::from(std::env::var_os("SLOT_PREVIEW").unwrap()).join(format!("{key}.png"));
        let mut encoder=png::Encoder::new(std::fs::File::create(out).unwrap(),face.w,face.h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&face.rgba).unwrap();
    }
}
