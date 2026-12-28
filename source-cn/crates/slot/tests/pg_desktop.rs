#![cfg(windows)]
use slot_gfx::{HostSurface,Surface,Compositor,ScreenEffect,Layout};
use winit::{application::ApplicationHandler,event_loop::{ActiveEventLoop,EventLoop},platform::windows::EventLoopBuilderExtWindows};
struct Scene {done:bool}
impl ApplicationHandler for Scene {
    fn resumed(&mut self,events:&ActiveEventLoop) {
        let surface=HostSurface::new(events).expect("desktop OpenGL window and context");
        let mut compositor=Compositor::new(&surface).expect("desktop compositor");
        compositor.set_picture([40.0/240.0,8.0/160.0,200.0/240.0,152.0/160.0]);
        compositor.set_game_fills_frame(true);compositor.set_screen_power(1.0);
        let pixels:Vec<u8>=(0..160).flat_map(|y| (0..240).flat_map(move |x| {let v=if (x/8+y/8)%2==0 {0}else{255};[v,v,v,255]})).collect();
        compositor.upload_game(&pixels);
        let mut frames=Vec::new();
        for (effect,name) in [(ScreenEffect::None,"plain"),(ScreenEffect::PgMono,"mono"),(ScreenEffect::PgGreen,"green")] {
            compositor.set_screen_effect(effect);compositor.begin_frame(Layout::Framed);compositor.draw_game();
            let pixels=compositor.read_frame();
            let (w,h)=compositor.frame_size();
            let path=std::path::Path::new(&std::env::var("SLOT_QA_OUTPUT").unwrap()).join(format!("pg-desktop-{name}.png"));
            let mut enc=png::Encoder::new(std::fs::File::create(path).unwrap(),w,h);enc.set_color(png::ColorType::Rgba);enc.write_header().unwrap().write_image_data(&pixels).unwrap();
            let error:unsafe extern "system" fn()->u32=unsafe{std::mem::transmute(surface.proc_address("glGetError"))};
            assert_eq!(unsafe{error()},0);
            frames.push(pixels);
        }
        assert_ne!(frames[0],frames[1]);assert_ne!(frames[0],frames[2]);assert_ne!(frames[1],frames[2]);
        self.done=true;events.exit();
    }
    fn window_event(&mut self,_:&ActiveEventLoop,_:winit::window::WindowId,_:winit::event::WindowEvent) {}
}
#[test]
#[ignore = "Requires desktop OpenGL and SLOT_QA_OUTPUT"]
fn pg_shaders_compile_and_draw_in_the_actual_windows_opengl_backend() {
    let events=EventLoop::builder().with_any_thread(true).build().unwrap();
    let mut scene=Scene{done:false};events.run_app(&mut scene).unwrap();assert!(scene.done);
}
