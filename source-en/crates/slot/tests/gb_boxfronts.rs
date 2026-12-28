use std::path::Path;
use slot_store::{Cart, Platform, Outline, ShellChoice, ShellFinish};
use slot_ui::{cover_label, cart_face, label_size};

fn cart(root: &Path, platform: Platform, outline: Outline) -> Cart {
    Cart { platform, stem: "Cover".into(), rom: root.join("Cover.gb"),
        label: Some(root.join("Cover.png")), title: String::new(), code: String::new(),
        shell: Some(ShellChoice { outline, colour: [160, 100, 180], finish: ShellFinish::Solid }) }
}
fn png(path: &Path, w: u32, h: u32, rgba: &[u8]) {
    let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), w, h);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
}
fn quadrants(w: u32, h: u32) -> Vec<u8> {
    (0..h).flat_map(|y| (0..w).flat_map(move |x| match (x < w/2, y < h/2) {
        (true,true) => [255,0,0,255], (false,true) => [0,255,0,255],
        (true,false) => [0,0,255,255], _ => [255,255,0,255],
    })).collect()
}
#[test]
fn square_fronts_fill_both_wells_with_all_four_corners_visible() {
    let d = tempfile::tempdir().unwrap();
    png(&d.path().join("Cover.png"), 600, 600, &quadrants(600,600));
    for (platform, outline, lx, ly) in [(Platform::Gb,Outline::Notched,56,95), (Platform::Gbc,Outline::Rounded,57,110)] {
        let c = cart(d.path(), platform, outline);
        assert_eq!(label_size(&c), (199,199));
        let face = cart_face(&c);
        for (x,y,rgb) in [(0,0,[255,0,0]), (198,0,[0,255,0]), (0,198,[0,0,255]), (198,198,[255,255,0])] {
            let i = (((ly+y)*face.w+lx+x)*4) as usize;
            assert_eq!(&face.rgba[i..i+3], &rgb);
        }
    }
}
#[test]
fn rectangular_fronts_keep_the_entire_picture_and_its_aspect() {
    let d = tempfile::tempdir().unwrap();
    for (w,h) in [(400,200),(200,400)] {
        png(&d.path().join("Cover.png"),w,h,&quadrants(w,h));
        let c = cart(d.path(),Platform::Gbc,Outline::Rounded);
        let art = cover_label(&c).unwrap();
        let at = |x:usize,y:usize| &art[(y*199+x)*4..][..3];
        if w>h {
            assert_eq!(at(0,49), &[255,0,0]); assert_eq!(at(198,148), &[255,255,0]);
            assert_eq!(at(0,48), &[141,141,144]); assert_eq!(at(198,149), &[141,141,144]);
        } else {
            assert_eq!(at(49,0), &[255,0,0]); assert_eq!(at(148,198), &[255,255,0]);
            assert_eq!(at(48,0), &[141,141,144]); assert_eq!(at(149,198), &[141,141,144]);
        }
    }
}
#[test]
fn old_wide_cache_is_rebuilt_and_matches_direct_face_art() {
    let d = tempfile::tempdir().unwrap();
    png(&d.path().join("Cover.png"),600,600,&quadrants(600,600));
    let c = cart(d.path(),Platform::Gb,Outline::Notched);
    let expected = slot::label_cache::label_art(d.path(),&c).unwrap();
    let path = slot::label_cache::cache_path(d.path(),&c);
    let mut old = std::fs::read(&path).unwrap();
    old[16..20].copy_from_slice(&223u32.to_le_bytes());
    old.resize(24+223*199*4, 17);
    std::fs::write(&path,old).unwrap();
    assert!(!slot::label_cache::fresh(d.path(),&c));
    assert_eq!(slot::label_cache::label_art(d.path(),&c).unwrap(),expected);
    assert_eq!(cover_label(&c).unwrap(),expected);
}
#[test]
#[ignore = "Requires SLOT_QA_BOXFRONTS and SLOT_QA_OUTPUT"]
fn export_real_boxfront_faces() {
    let labels = std::env::var("SLOT_QA_BOXFRONTS").unwrap();
    let out = std::env::var("SLOT_QA_OUTPUT").unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let mut count = 0;
    for (dir,platform,outline) in [("GB",Platform::Gb,Outline::Notched),("GBC",Platform::Gbc,Outline::Rounded)] {
        let mut files: Vec<_> = std::fs::read_dir(Path::new(&labels).join(dir)).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().is_some_and(|e|e=="png")).collect();
        files.sort();
        for (n,path) in files.iter().enumerate() {
            let mut c = cart(Path::new(&labels),platform,outline);
            c.label=Some(path.clone());
            let art = cover_label(&c).expect("all provided PNG covers decode");
            assert_eq!(art.len(),199*199*4);
            if n<5 {
                let face=cart_face(&c);
                png(&Path::new(&out).join(format!("{dir}-{n}.png")),face.w,face.h,&face.rgba);
            }
            count+=1;
        }
    }
    assert_eq!(count,273);
}
