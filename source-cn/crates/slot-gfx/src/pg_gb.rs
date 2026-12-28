//! GLES2 port of Harlequin's six-stage console-border GB shader.
//! Palette/background texels are constant in the supplied upstream PNGs, so uniforms
//! replace those samplers. Pass 0 then needs exactly eight texture units (GLES2's minimum).
//! The supplied tmp.png border is wholly transparent; pass 5 is the equivalent blit.
use crate::{gl::{texture, uniform_location}, pipeline::{SRC_W,SRC_H}, quad::Quad,
    surface::{GfxError,OUT_W,OUT_H}};

const W: u32 = 480;
const H: u32 = 432;
const VERT: &str = "attribute vec2 a_pos; varying vec2 v_uv; void main(){v_uv=a_pos;gl_Position=vec4(a_pos*2.0-1.0,0.0,1.0);}";
const FRAGS: [&str;6] = [include_str!("../assets/pg-gb/pass0.glsl"),include_str!("../assets/pg-gb/pass1.glsl"),
    include_str!("../assets/pg-gb/pass2.glsl"),include_str!("../assets/pg-gb/pass3.glsl"),
    include_str!("../assets/pg-gb/pass4.glsl"),include_str!("../assets/pg-gb/pass5.glsl")];

pub struct PgGb {
    programs: Vec<u32>, textures: [u32;5], fbos: [u32;5], history: [u32;7], cursor: usize,
}
impl PgGb {
    pub fn new(frame: &[u8]) -> Result<Self,GfxError> {
        #[cfg(feature = "test-support")]
        if std::env::var_os("SLOT_TEST_PG_ERROR").is_some() {return Err(GfxError::Shader("injected PG QA failure".into()));}
        let mut this=Self { programs:Vec::new(),textures:[0;5],fbos:[0;5],history:[0;7],cursor:0 };
        for (i,frag) in FRAGS.iter().enumerate() {
            this.programs.push(crate::shaders::program(if i==5 {crate::shaders::RECT_VERT} else {VERT},frag)?);
        }
        unsafe {
            let mut target=0;gl::GetIntegerv(gl::FRAMEBUFFER_BINDING,&mut target);
            gl::GenFramebuffers(5,this.fbos.as_mut_ptr());
            for i in 0..5 {
                this.textures[i]=texture(W,H,if i==4 {gl::LINEAR} else {gl::NEAREST},gl::CLAMP_TO_EDGE,gl::RGBA,None);
                gl::BindFramebuffer(gl::FRAMEBUFFER,this.fbos[i]);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,this.textures[i],0);
                let status=gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
                if status!=gl::FRAMEBUFFER_COMPLETE {
                    gl::BindFramebuffer(gl::FRAMEBUFFER,target as u32);
                    return Err(GfxError::Framebuffer(status));
                }
            }
            gl::BindFramebuffer(gl::FRAMEBUFFER,target as u32);
            for tex in &mut this.history {*tex=texture(SRC_W,SRC_H,gl::NEAREST,gl::CLAMP_TO_EDGE,gl::BGRA,Some(frame));}
        }
        Ok(this)
    }
    fn write(tex:u32, frame:&[u8]) { unsafe {
        gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
        gl::PixelStorei(gl::UNPACK_ALIGNMENT,1);
        gl::TexSubImage2D(gl::TEXTURE_2D,0,0,0,SRC_W as i32,SRC_H as i32,gl::BGRA,gl::UNSIGNED_BYTE,frame.as_ptr().cast());
    }}
    pub fn previous(&mut self, frame:&[u8]) {
        self.cursor=(self.cursor+6)%7;
        Self::write(self.history[self.cursor],frame);
    }
    pub fn reset(&mut self, frame:&[u8]) {for &tex in &self.history {Self::write(tex,frame);} self.cursor=0;}
    pub fn draw(&self,input:u32,src:[f32;4],pic:[f32;4],rect:[f32;4],bright:f32,mono:bool,live:bool,quad:&Quad) {unsafe {
        let mut target=0;let mut viewport=[0;4];
        gl::GetIntegerv(gl::FRAMEBUFFER_BINDING,&mut target);gl::GetIntegerv(gl::VIEWPORT,viewport.as_mut_ptr());
        let blend=gl::IsEnabled(gl::BLEND)==gl::TRUE;gl::Disable(gl::BLEND);
        for (i,&program) in self.programs.iter().enumerate() {
            if i==5 {
                gl::BindFramebuffer(gl::FRAMEBUFFER,target as u32);gl::Viewport(viewport[0],viewport[1],viewport[2],viewport[3]);
            } else {gl::BindFramebuffer(gl::FRAMEBUFFER,self.fbos[i]);gl::Viewport(0,0,W as i32,H as i32);}
            gl::UseProgram(program);
            let u=|name:&str| uniform_location(program,name);
            gl::Uniform1i(u("Source"),0);gl::Uniform1f(u("Mono"),if mono {1.0}else{0.0});
            gl::Uniform1f(u("Brightness"),bright);
            gl::Uniform2f(u("Texel"),1.0/W as f32,1.0/H as f32);
            gl::Uniform4f(u("Pic"),pic[0],pic[1],pic[2]-pic[0],pic[3]-pic[1]);
            gl::Uniform4f(u("SourceRect"),src[0],src[1],src[2],src[3]);
            // Exact palette pixels at (0.25,0.5) and (0.75,0.5), respectively.
            let (bg,fg)=if mono {([166.,172.,132.],[18.,25.,34.])}else{([161.,161.,0.],[0.,90.,170.])};
            gl::Uniform3f(u("Background"),bg[0]/255.,bg[1]/255.,bg[2]/255.);
            gl::Uniform3f(u("Foreground"),fg[0]/255.,fg[1]/255.,fg[2]/255.);
            if i==0 {
                for n in 0..7 {
                    gl::ActiveTexture(gl::TEXTURE1+n as u32);
                    gl::BindTexture(gl::TEXTURE_2D,if live {self.history[(self.cursor+n)%7]}else{input});
                    gl::Uniform1i(u(&format!("History{n}")),n as i32+1);
                }
            }
            if i==4 {
                gl::ActiveTexture(gl::TEXTURE1);gl::BindTexture(gl::TEXTURE_2D,self.textures[1]);
                gl::Uniform1i(u("Matrix"),1);
            }
            if i==5 {
                gl::Uniform4f(u("u_rect"),rect[0],rect[1],rect[2],rect[3]);
                gl::Uniform2f(u("u_target"),OUT_W as f32,OUT_H as f32);
            }
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D,if i==0 {input}else{self.textures[i-1]});
            quad.draw();
        }
        gl::ActiveTexture(gl::TEXTURE0);
        if blend {gl::Enable(gl::BLEND);}
    }}
}
impl Drop for PgGb {fn drop(&mut self) {unsafe {
    for &program in &self.programs {gl::DeleteProgram(program);}
    gl::DeleteTextures(5,self.textures.as_ptr());gl::DeleteFramebuffers(5,self.fbos.as_ptr());
    gl::DeleteTextures(7,self.history.as_ptr());
}}}
