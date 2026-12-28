use crate::ghost::{FrameBlend, Ghost, Lcd};
use crate::lcd3x::ScreenEffect;
use crate::power::{screen_brightness, screen_rect_above};
use crate::quad::Quad;
use crate::shaders::{GAME_FRAG, RECT_VERT};
use crate::surface::{GfxError, OUT_H, OUT_W};

pub const SCALE: u32 = 3;
pub const SRC_W: u32 = OUT_W / SCALE;
pub const SRC_H: u32 = OUT_H / SCALE;

pub const WHOLE_TEXTURE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

const FULL: [f32; 4] = [0.0, 0.0, OUT_W as f32, OUT_H as f32];

pub struct GamePass {
    layout: [f32;4],
    pg_gb: std::cell::OnceCell<Result<crate::pg_gb::PgGb, String>>,
    sizes: [(u32,u32);2],
    last_frame: Vec<u8>,
    four_pass: std::cell::OnceCell<Result<crate::four_pass::FourPass, String>>,
    shader_error: std::cell::RefCell<Option<String>>,
    four_pass_failed: std::cell::Cell<bool>,
    failure_reported: std::cell::Cell<bool>,
    prog: gl::types::GLuint,
    game: [gl::types::GLuint; 2],
    at: usize,
    held: usize,
    blend: FrameBlend,
    lcd: Lcd,
    ghost: Ghost,

    u_rect: gl::types::GLint,
    u_bright: gl::types::GLint,
    u_uv: gl::types::GLint,
    u_mode: gl::types::GLint,
    u_paper_size: gl::types::GLint,
    u_fbo: gl::types::GLint,
    fbo_scale: [f32; 2],
    u_origin: gl::types::GLint,
    origin: [f32; 2],
    u_pic: gl::types::GLint,
    pic: [f32; 4],
    paper: gl::types::GLuint,
    paper_size: f32,
    effect: ScreenEffect,
    power: f32,
    fills: bool,
    /// Pixels kept for the carousel footer. The picture scales in the space above them.
    bottom: f32,
    src: [f32; 4],
}

impl GamePass {
    pub fn new() -> Result<Self, GfxError> {
        let prog = crate::shaders::program(RECT_VERT, GAME_FRAG)?;
        let game = [0, 1].map(|_| {
            crate::gl::texture(SRC_W, SRC_H, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::BGRA, None)
        });

        let paper = crate::gl::texture(
            1,
            1,
            gl::NEAREST,
            gl::REPEAT,
            crate::gl::gray_format(),
            Some(&[255]),
        );
        let (u_rect, u_bright, u_uv, u_mode, u_paper_size, u_pic, u_fbo, u_origin);
        unsafe {
            gl::UseProgram(prog);
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_game"), 0);
            gl::Uniform2f(
                crate::gl::uniform_location(prog, "u_src"),
                SRC_W as f32,
                SRC_H as f32,
            );
            gl::Uniform2f(
                crate::gl::uniform_location(prog, "u_target"),
                OUT_W as f32,
                OUT_H as f32,
            );
            u_rect = crate::gl::uniform_location(prog, "u_rect");
            u_bright = crate::gl::uniform_location(prog, "u_bright");
            u_uv = crate::gl::uniform_location(prog, "u_uv");
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_paper"), 1);
            u_mode = crate::gl::uniform_location(prog, "u_mode");
            u_paper_size = crate::gl::uniform_location(prog, "u_paper_size");
            u_fbo = crate::gl::uniform_location(prog, "u_fbo");
            u_pic = crate::gl::uniform_location(prog, "u_pic");
            u_origin = crate::gl::uniform_location(prog, "u_origin");
        }
        Ok(GamePass {
            pg_gb: std::cell::OnceCell::new(),
            sizes:[(SRC_W,SRC_H);2],
            last_frame: vec![255; (SRC_W*SRC_H*4) as usize],
            four_pass: std::cell::OnceCell::new(),
            shader_error: std::cell::RefCell::new(None),
            four_pass_failed: std::cell::Cell::new(false),
            failure_reported: std::cell::Cell::new(false),
            prog,
            layout: FULL,
            game,
            at: 0,
            held: 0,
            blend: FrameBlend::Off,
            lcd: Lcd::Gba,
            ghost: Ghost::new()?,
            u_rect,
            u_bright,
            u_uv,
            u_mode,
            u_paper_size,
            u_fbo,
            fbo_scale: [1.0, 1.0],
            u_origin,
            origin: [0.0, 0.0],
            u_pic,
            pic: WHOLE_TEXTURE,
            paper,
            paper_size: 1.0,
            effect: ScreenEffect::Lcd3x,
            power: 1.0,
            fills: false,
            bottom: 0.0,
            src: WHOLE_TEXTURE,
        })
    }

    pub fn set_power(&mut self, t: f32) {
        self.power = t.clamp(0.0, 1.0);
    }

    pub fn set_bottom(&mut self, px: f32) {
        self.bottom = px.max(0.0);
    }

    pub fn frame(&self) -> (f32, f32, f32, f32) {
        self.placed()
    }

    fn placed(&self) -> (f32, f32, f32, f32) {
        let foot = self.bottom;
        match self.fills {
            true => (0.0, 0.0, OUT_W as f32, OUT_H as f32 - foot),
            false => screen_rect_above(self.power, foot),
        }
    }

    pub fn set_layout(&mut self, rect: [f32;4]) { self.layout = rect; }

    pub fn set_fills_frame(&mut self, on: bool) {
        self.fills = on;
    }

    pub fn set_picture(&mut self, rect: [f32; 4]) {
        self.pic = rect;
    }

    pub fn set_fbo_scale(&mut self, x: f32, y: f32) {
        self.fbo_scale = [x, y];
    }

    pub fn set_origin(&mut self, x: f32, y: f32) {
        self.origin = [x, y];
    }

    pub fn set_effect(&mut self, effect: ScreenEffect) {
        if self.effect != effect {self.failure_reported.set(false);}
        if self.effect != effect && matches!(effect, ScreenEffect::PgMono | ScreenEffect::PgGreen) {
            if let Some(Ok(chain)) = self.pg_gb.get_mut() {chain.reset(&self.last_frame);}
        }
        self.effect = effect;
    }

    pub fn set_blend(&mut self, blend: FrameBlend, quad: &Quad) {
        if blend != self.blend {
            self.blend = blend;
            self.reblend(quad);
        }
    }

    pub fn set_lcd(&mut self, lcd: Lcd, quad: &Quad) {
        if lcd != self.lcd {
            self.lcd = lcd;
            self.reblend(quad);
        }
    }

    pub fn cut(&mut self) {
        self.held = 0;
        self.ghost.reset();
    }

    fn reblend(&mut self, quad: &Quad) {
        self.ghost.reset();
        let (game, last) = (self.game[self.at], self.game[1 - self.at]);
        match (self.blend, self.held) {
            (_, 0) | (FrameBlend::Off, _) => {}
            (_, 1) => self.ghost.respond(game, [0.0; 2], quad),
            (FrameBlend::Mix, _) => {
                self.ghost.respond(last, [0.0; 2], quad);
                self.ghost.mix(game, last, quad);
            }
            (FrameBlend::Ghosting, _) => {
                self.ghost.respond(last, [0.0; 2], quad);
                self.ghost.respond(game, self.lcd.response(), quad);
            }
        }
    }

    pub fn set_paper(&mut self, size: u32, gray: &[u8]) {
        let tex = crate::gl::texture(
            size,
            size,
            gl::NEAREST,
            gl::REPEAT,
            crate::gl::gray_format(),
            Some(gray),
        );
        unsafe { gl::DeleteTextures(1, &self.paper) };
        self.paper = tex;
        self.paper_size = size as f32;
    }

    pub fn set_source_rect(&mut self, rect: [f32; 4]) {
        self.src = rect;
    }

    pub fn upload(&mut self, xrgb8888: &[u8], quad: &Quad) {
        self.upload_sized(xrgb8888,(SRC_W,SRC_H),quad);
    }
    pub fn upload_sized(&mut self,xrgb8888:&[u8],size:(u32,u32),quad:&Quad) {
        if xrgb8888.len() < (size.0 * size.1 * 4) as usize {
            return;
        }
        if matches!(self.effect, ScreenEffect::PgMono | ScreenEffect::PgGreen) {
            if let Some(Ok(chain)) = self.pg_gb.get_mut() {chain.previous(&self.last_frame);}
        }
        let last = self.game[self.at];
        self.at = 1 - self.at;
        let game = self.game[self.at];
        self.held = (self.held + 1).min(2);
        if size==(SRC_W,SRC_H) {self.last_frame.copy_from_slice(&xrgb8888[..(SRC_W*SRC_H*4) as usize]);}
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, game);
            gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
            if self.sizes[self.at]!=size {
                gl::TexImage2D(gl::TEXTURE_2D,0,crate::gl::internal_format(gl::BGRA),size.0 as i32,size.1 as i32,0,gl::BGRA,gl::UNSIGNED_BYTE,std::ptr::null());
                self.sizes[self.at]=size;
            }
            gl::TexSubImage2D(
                gl::TEXTURE_2D,
                0,
                0,
                0,
                size.0 as i32,
                size.1 as i32,
                gl::BGRA,
                gl::UNSIGNED_BYTE,
                xrgb8888.as_ptr() as *const std::ffi::c_void,
            );
        }
        match self.blend {
            FrameBlend::Off => {}
            FrameBlend::Mix => self.ghost.mix(game, last, quad),
            FrameBlend::Ghosting => self.ghost.respond(game, self.lcd.response(), quad),
        }
    }

    pub fn draw(&self, quad: &Quad) {
        let src = match self.effect {
            ScreenEffect::Grid if self.layout == FULL => whole_scale_source(self.src, self.fbo_scale),
            _ => self.src,
        };
        let game = self.game[self.at];
        let shown = match self.blend {
            FrameBlend::Off => game,
            FrameBlend::Mix | FrameBlend::Ghosting => self.ghost.texture().unwrap_or(game),
        };
        self.draw_source(shown, quad, src, true);
    }

    pub fn draw_still(&self, tex: gl::types::GLuint, quad: &Quad) {
        self.draw_source(tex, quad, self.src, false);
    }

    pub fn take_shader_error(&self)->Option<String> {self.shader_error.borrow_mut().take()}

    fn draw_source(&self, tex: gl::types::GLuint, quad: &Quad, src: [f32; 4], live: bool) {
        let (x, y, w, h) = self.placed();
        let [lx, ly, lw, lh] = self.layout;
        let sx = lw / OUT_W as f32;
        let sy = lh / OUT_H as f32;
        let (x,y,w,h) = (lx+x*sx, ly+y*sy, w*sx, h*sy);
        let bright = if self.fills {
            1.0
        } else {
            screen_brightness(self.power)
        };
        if matches!(self.effect, ScreenEffect::PgMono | ScreenEffect::PgGreen) && self.power > 0.0 {
            let chain = self.pg_gb.get_or_init(|| {
                crate::pg_gb::PgGb::new(&self.last_frame).map_err(|e| {
                    let message=e.to_string();eprintln!("slot: PG GB unavailable: {message}");message
                })
            });
            if let Ok(chain) = chain {
                chain.draw(tex,src,self.pic,[x,y,w,h],bright,self.effect==ScreenEffect::PgMono,live,quad);
                return;
            }
        }
        if self.effect == ScreenEffect::FourPass && self.power > 0.0 {
            let chain = self.four_pass.get_or_init(|| {
                eprintln!("slot: four-pass: initializing on first use");
                crate::four_pass::FourPass::new().map_err(|err| {
                    let message = err.to_string();
                    eprintln!("slot: four-pass: unavailable; using unfiltered picture: {message}");
                    message
                })
            });
            if let Ok(chain) = chain {
                if !self.four_pass_failed.get() {
                    match chain.draw(tex, src, [x,y,w,h], bright) {
                        Ok(()) => return,
                        Err(e) => {self.four_pass_failed.set(true);eprintln!("slot: four-pass: {e}");}
                    }
                }
            }
        }
        if self.effect==ScreenEffect::FourPass && self.power>0.0 && !self.failure_reported.replace(true) {
            let error=match self.four_pass.get() {Some(Err(e))=>e.clone(),_=>"four-pass draw failed".into()};
            *self.shader_error.borrow_mut()=Some(error);
        }
        // The footer covers the bottom of a full-frame picture. Keep the part that sat above
        // it, so opening the scale does not squash the picture into the shorter rect.
        let mut src = src;
        if self.bottom > 0.0 {
            src[3] *= (OUT_H as f32 - self.bottom) / OUT_H as f32;
        }
        unsafe {
            gl::UseProgram(self.prog);
            gl::Uniform4f(self.u_rect, x, y, w, h);
            gl::Uniform4f(self.u_uv, src[0], src[1], src[2], src[3]);
            gl::Uniform1f(self.u_bright, bright);
            let mode = if matches!(self.effect, ScreenEffect::FourPass | ScreenEffect::PgMono | ScreenEffect::PgGreen) { 0.0 } else { self.effect.mode() };
            gl::Uniform1f(self.u_mode, mode);
            gl::Uniform1f(self.u_paper_size, self.paper_size);
            gl::Uniform2f(self.u_fbo, self.fbo_scale[0], self.fbo_scale[1]);
            gl::Uniform2f(self.u_origin, self.origin[0], self.origin[1]);
            gl::Uniform4f(
                self.u_pic,
                self.pic[0],
                self.pic[1],
                self.pic[2],
                self.pic[3],
            );
            gl::ActiveTexture(gl::TEXTURE1);
            gl::BindTexture(gl::TEXTURE_2D, self.paper);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, tex);
            let crt = matches!(self.effect, ScreenEffect::CrtZfast | ScreenEffect::CrtOneTap | ScreenEffect::CrtSoft);
            if crt {
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            }
            quad.draw();
            if crt {
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
            }
        }
    }
}

fn whole_scale_source(src: [f32; 4], fbo: [f32; 2]) -> [f32; 4] {
    let (x, w) = whole_scale(src[0], src[2], SRC_W as f32, OUT_W as f32 * fbo[0]);
    let (y, h) = whole_scale(src[1], src[3], SRC_H as f32, OUT_H as f32 * fbo[1]);
    [x, y, w, h]
}

fn whole_scale(at: f32, len: f32, texels: f32, out: f32) -> (f32, f32) {
    let shown = len * texels;
    let scale = (out / shown).ceil();
    let trim = scale * shown - out;
    if trim >= 0.1 * shown {
        return (at, len);
    }
    let top = (trim / 2.0).floor();
    (at + top / scale / texels, out / scale / texels)
}

impl Drop for GamePass {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(2, self.game.as_ptr());
            gl::DeleteTextures(1, &self.paper);
            gl::DeleteProgram(self.prog);
        }
    }
}
