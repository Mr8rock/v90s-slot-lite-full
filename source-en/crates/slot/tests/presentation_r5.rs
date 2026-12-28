mod common;
use slot::app::App;
use slot_input::{Action, Btn};
use slot_store::{Cart, Platform, Outline, ShellChoice, ShellFinish, SlotState, write_slot_state};
use slot_ui::{Canvas, Draw, Shelf, SlotChrome, TexId, GbShell, gb_silhouette, GB_CART_W, GB_CART_H, MOUTH_W};

fn cart(platform: Platform, outline: Outline) -> Cart {
    Cart { platform, stem: "Cover".into(), rom: "Cover.gb".into(), label: None,
        title: String::new(), code: String::new(), shell: Some(ShellChoice {
            outline, colour: [160,100,180], finish: ShellFinish::Solid }) }
}
fn quad(draws: &[Draw], face: TexId) -> (f32,f32,f32,f32) {
    draws.iter().find_map(|d| match *d { Draw::Tex { x,y,w,h,tex,.. } if tex==face => Some((x,y,w,h)), _=>None }).unwrap()
}
#[test]
fn gb_and_gbc_visible_bodies_match_the_slot_and_enter_without_a_size_jump() {
    let face=TexId::from_raw(101);
    for (platform,outline,shell) in [(Platform::Gb,Outline::Notched,GbShell::Notched),(Platform::Gbc,Outline::Rounded,GbShell::Rounded)] {
        let c=cart(platform,outline);
        let mask=gb_silhouette(shell,GB_CART_W,GB_CART_H);
        let visible=(0..GB_CART_W as usize).filter(|&x| mask.iter().skip(x).step_by(GB_CART_W as usize).any(|&a|a>=128)).count() as f32;
        for canvas in [Canvas::FRAMED,Canvas {w:640.0,h:480.0}] {
            let mut shelf=Shelf::new(vec![c.clone(),c.clone(),c.clone()]);
            shelf.set_faces(vec![face,TexId::from_raw(102),TexId::from_raw(103)]);
            let mut row=Vec::new(); shelf.draw_row(canvas,None,0.0,0.0,1.0,&mut row);
            let (x,y,w,h)=quad(&row,face);
            assert!((w*visible/GB_CART_W as f32-MOUTH_W).abs()<0.01);
            assert!((w/h-GB_CART_W as f32/GB_CART_H as f32).abs()<0.0001);
            assert!((x+w/2.0-canvas.w/2.0).abs()<0.01);
            // The insertion animation must use the same scaled starting quad.
            let (rest,scale)=shelf.selected_at(canvas);
            let mut insertion=Vec::new();
            SlotChrome { cart:&c,face:Some(face),rest,scale,seat:0.0,alert:None,dim:0.0,
                screen:0.0,game:false,over:true,behind:[None,None],slot:None,canvas }.draw(&mut insertion);
            let actual=quad(&insertion,face);
            for (a,b) in [x,y,w,h].into_iter().zip([actual.0,actual.1,actual.2,actual.3]) {assert!((a-b).abs()<0.01);}
            shelf.right();
            for _ in 0..5 {shelf.update(1.0/60.0);}
            let selected=TexId::from_raw(102);
            let (rest,scale)=shelf.selected_at(canvas);
            row.clear();shelf.draw_row(canvas,None,0.0,0.0,1.0,&mut row);
            let moving=quad(&row,selected);
            assert!((moving.0-rest).abs()<0.01);
            assert!((moving.2-GB_CART_W as f32*scale).abs()<0.01);
        }
    }
}
#[test]
fn title_uses_the_r11_font_layout_and_native_canvas_fit() {
    let title=slot_ui::title_line_face("口袋妖怪 水晶(内置金手指)二改");
    let r11=slot_ui::navigation::title("口袋妖怪 水晶(内置金手指)二改");
    assert_eq!((title.w,title.h),(664,76));
    assert!(title.rgba.chunks_exact(4).zip(r11.rgba.chunks_exact(4)).any(|(a,b)| b[3]==0 && a[3]>0 && a[..3]==[0,0,0]));
    for (outlined,plain) in title.rgba.chunks_exact(4).zip(r11.rgba.chunks_exact(4)) {
        assert!(outlined[3]>=plain[3]);
        if plain[3]==255 {assert_eq!(outlined,plain);}
    }
    let face=TexId::from_raw(104);
    for canvas in [Canvas::FRAMED,Canvas {w:640.0,h:480.0}] {
        let mut draws=Vec::new();
        slot_ui::draw_slot_title(canvas,slot_ui::Printed::new(face,664),1.0,&mut draws);
        let (x,y,w,h)=quad(&draws,face);let scale=(canvas.w/720.0).min(1.0);
        assert_eq!((y,w,h),(14.0*scale,664.0*scale,76.0*scale));
        assert!((x+w/2.0-canvas.w/2.0).abs()<0.01);
    }
}
#[test]
fn title_is_visible_on_the_first_frame_and_immediately_after_switching_platform() {
    let d=common::tmp_root_with_carts(&["Emerald"]);
    common::write_gb_cart(&d,"Tetris","TETRIS");
    let face=TexId::from_raw(105);
    for enabled in [true,false] {
        write_slot_state(d.path(),&SlotState{clock_set:true,show_titles:enabled,..Default::default()}).unwrap();
        let mut a=App::boot(d.path());
        for step in 0..2 {
            if step==1 {a.apply(Action::NextShelf);}
            a.set_shelf_title_face(face,664);
            let mut draws=Vec::new();a.draw(&mut draws);
            assert_eq!(draws.iter().any(|d|matches!(d,Draw::Tex {tex,alpha,..} if *tex==face && *alpha==1.0)),enabled);
            if enabled {assert_eq!(a.title_text().as_deref(),Some(if step==0 {"Emerald"}else{"Tetris"}));}
        }
    }
}
