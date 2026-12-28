//! Fixed RetroArch-compatible four-pass preset. Default scale means input size
//! for intermediate passes and viewport size for the last pass. Filtering
//! inherits Slot's nearest-neighbour default; no per-pass override is applied.
use crate::gl::{texture, uniform_location};
use crate::pipeline::{SRC_H, SRC_W};
use crate::surface::{GfxError, OUT_H, OUT_W};

const SOURCES: [&str; 4] = [
    include_str!("../assets/four-pass/gba-color.glsl"),
    include_str!("../assets/four-pass/nds-color.glsl"),
    include_str!("../assets/four-pass/zfast_lcd.glsl"),
    include_str!("../assets/four-pass/lcd1x.glsl"),
];
const NAMES: [&str;4] = ["gba-color","nds-color","zfast_lcd","lcd1x"];
pub const PARAMETERS: [(&str, f32); 5] = [
    ("darken_screen", 1.0), ("BORDERMULT", 10.0), ("GBAGAMMA", 0.0),
    ("BRIGHTEN_SCANLINES", 12.0), ("BRIGHTEN_LCD", 5.0),
];

pub struct FourPass {
    programs: Vec<u32>,
    textures: [u32; 2],
    fbos: [u32; 2],
    vbo: u32,
    vao: u32,
    checked: std::cell::Cell<bool>,
}

impl FourPass {
    pub fn new() -> Result<Self, GfxError> {
        #[cfg(feature = "test-support")]
        if std::env::var_os("SLOT_TEST_FOUR_PASS_ERROR").is_some() {
            return Err(GfxError::Shader("injected QA failure".into()));
        }
        let mut this = Self { programs: Vec::new(), textures: [0;2], fbos: [0;2], vbo: 0, vao: 0, checked: std::cell::Cell::new(false) };
        for (i, original) in SOURCES.into_iter().enumerate() {
            // Mali's GLES lexer rejects quoted labels in RetroArch parameter pragmas.
            // These are UI metadata, not shader code: values come from PARAMETERS.
            let src = shader_source(original);
            #[cfg(feature = "test-support")]
            let src = if std::env::var_os("SLOT_TEST_FOUR_PASS_UPSTREAM").is_some() {original.into()} else {src};
            let src = src.replace("varying COMPAT_PRECISION vec2 invSize;", "COMPAT_VARYING COMPAT_PRECISION vec2 invSize;");
            let version = if crate::gl::es() { "#version 100\n" } else { "#version 330 core\n" };
            let vert = format!("{version}#define VERTEX\n#define PARAMETER_UNIFORM\n{src}");
            let frag = format!("{version}#define FRAGMENT\n#define PARAMETER_UNIFORM\n#define main retro_main\n{src}\n#undef main\nuniform float slot_brightness;\nvoid main() {{ retro_main(); FragColor = vec4(FragColor.rgb * slot_brightness, 1.0); }}\n");
            this.programs.push(crate::gl::program(&vert, &frag)
                .map_err(|e| GfxError::Shader(format!("pass {i} {}: {e}",NAMES[i])))?);
            eprintln!("slot: four-pass: pass {i} {} linked (parameter metadata removed)",NAMES[i]);
        }
        unsafe {
            let mut previous = 0;
            gl::GetIntegerv(gl::FRAMEBUFFER_BINDING, &mut previous);
            gl::GenFramebuffers(2, this.fbos.as_mut_ptr());
            for i in 0..2 {
                this.textures[i] = texture(SRC_W, SRC_H, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::RGBA, None);
                gl::BindFramebuffer(gl::FRAMEBUFFER, this.fbos[i]);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, this.textures[i], 0);
                let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
                if status != gl::FRAMEBUFFER_COMPLETE {
                    gl::BindFramebuffer(gl::FRAMEBUFFER, previous as u32);
                    return Err(GfxError::Framebuffer(status));
                }
            }
            gl::BindFramebuffer(gl::FRAMEBUFFER, previous as u32);
            gl::GenBuffers(1, &mut this.vbo);
            if !crate::gl::es() { gl::GenVertexArrays(1, &mut this.vao); }
        }
        Ok(this)
    }

    pub fn draw(&self, input: u32, src: [f32;4], rect: [f32;4], brightness: f32) -> Result<(),GfxError> {
        unsafe {
            let check = !self.checked.replace(true);
            if check {let before=gl::GetError();if before!=gl::NO_ERROR {eprintln!("slot: four-pass: preexisting GL error 0x{before:x}");}}
            let mut target = 0;
            let mut viewport = [0;4];
            let mut old_buffer = 0;
            let mut old_vao = 0;
            gl::GetIntegerv(gl::FRAMEBUFFER_BINDING, &mut target);
            gl::GetIntegerv(gl::VIEWPORT, viewport.as_mut_ptr());
            gl::GetIntegerv(gl::ARRAY_BUFFER_BINDING, &mut old_buffer);
            if !crate::gl::es() { gl::GetIntegerv(gl::VERTEX_ARRAY_BINDING, &mut old_vao); gl::BindVertexArray(self.vao); }
            let blend = gl::IsEnabled(gl::BLEND) == gl::TRUE;
            let scissor = gl::IsEnabled(gl::SCISSOR_TEST) == gl::TRUE;
            gl::Disable(gl::SCISSOR_TEST);
            gl::Disable(gl::BLEND);
            gl::ActiveTexture(gl::TEXTURE0);
            let mut tex = input;
            for (i, &p) in self.programs.iter().enumerate() {
                let last = i == 3;
                let uv = if last { src } else { [0.0, 0.0, 1.0, 1.0] };
                let (output, matrix) = if last {
                    gl::BindFramebuffer(gl::FRAMEBUFFER, target as u32);
                    gl::Viewport(viewport[0], viewport[1], viewport[2], viewport[3]);
                    let [x,y,w,h] = rect;
                    ([w * viewport[2] as f32 / OUT_W as f32, h * viewport[3] as f32 / OUT_H as f32],
                     [2.0*w/OUT_W as f32,0.0,0.0,0.0, 0.0,-2.0*h/OUT_H as f32,0.0,0.0, 0.0,0.0,1.0,0.0, 2.0*x/OUT_W as f32-1.0,1.0-2.0*y/OUT_H as f32,0.0,1.0])
                } else {
                    gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbos[i % 2]);
                    gl::Viewport(0, 0, SRC_W as i32, SRC_H as i32);
                    ([SRC_W as f32,SRC_H as f32], [2.0,0.0,0.0,0.0, 0.0,2.0,0.0,0.0, 0.0,0.0,1.0,0.0, -1.0,-1.0,0.0,1.0])
                };
                gl::UseProgram(p);
                gl::Uniform1i(uniform_location(p,"Texture"), 0);
                gl::Uniform1i(uniform_location(p,"FrameDirection"), 1);
                gl::Uniform1i(uniform_location(p,"FrameCount"), 0);
                gl::Uniform1f(uniform_location(p,"slot_brightness"), if last {brightness} else {1.0});
                for name in ["TextureSize", "InputSize", "OrigInputSize"] { gl::Uniform2f(uniform_location(p,name), SRC_W as f32, SRC_H as f32); }
                gl::Uniform2f(uniform_location(p,"OutputSize"), output[0],output[1]);
                for (name,value) in PARAMETERS { gl::Uniform1f(uniform_location(p,name),value); }
                gl::UniformMatrix4fv(uniform_location(p,"MVPMatrix"),1,gl::FALSE,matrix.as_ptr());
                gl::BindTexture(gl::TEXTURE_2D,tex);
                let [u,v,w,h]=uv;
                let vertices: [f32;16]=[0.0,0.0,u,v, 1.0,0.0,u+w,v, 0.0,1.0,u,v+h, 1.0,1.0,u+w,v+h];
                gl::BindBuffer(gl::ARRAY_BUFFER,self.vbo);
                gl::BufferData(gl::ARRAY_BUFFER,std::mem::size_of_val(&vertices) as isize,vertices.as_ptr().cast(),gl::STREAM_DRAW);
                gl::EnableVertexAttribArray(0);
                gl::EnableVertexAttribArray(1);
                gl::VertexAttribPointer(0,2,gl::FLOAT,gl::FALSE,16,std::ptr::null());
                gl::VertexAttribPointer(1,2,gl::FLOAT,gl::FALSE,16,8usize as *const _);
                gl::DisableVertexAttribArray(2);
                gl::VertexAttrib4f(2,1.0,1.0,1.0,1.0);
                gl::DrawArrays(gl::TRIANGLE_STRIP,0,4);
                if !last { tex=self.textures[i % 2]; }
            }
            gl::DisableVertexAttribArray(1);
            if blend { gl::Enable(gl::BLEND); }
            if scissor {gl::Enable(gl::SCISSOR_TEST);}
            if !crate::gl::es() { gl::BindVertexArray(old_vao as u32); }
            gl::BindBuffer(gl::ARRAY_BUFFER,old_buffer as u32);
            if check {
                let error=gl::GetError();
                if error!=gl::NO_ERROR {return Err(GfxError::Context(format!("four-pass draw GL error 0x{error:x}")));}
                eprintln!("slot: four-pass: all 4 passes rendered; darken=1 border=10 gamma=0 scanlines=12 lcd=5");
            }
        }
        Ok(())
    }
}

impl Drop for FourPass {
    fn drop(&mut self) {
        unsafe {
            for &p in &self.programs { gl::DeleteProgram(p); }
            gl::DeleteTextures(2,self.textures.as_ptr());
            gl::DeleteFramebuffers(2,self.fbos.as_ptr());
            gl::DeleteBuffers(1,&self.vbo);
            if self.vao != 0 { gl::DeleteVertexArrays(1,&self.vao); }
        }
    }
}

// RetroArch interprets these pragmas on the CPU. They must not reach the GLES
// compiler: some Mali drivers tokenize the quoted labels as invalid characters.
fn shader_source(src: &str) -> String {
    src.lines().filter(|line| {
        let mut words=line.split_whitespace();
        !(words.next()==Some("#pragma") && words.next()==Some("parameter"))
    }).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_parameter_labels_are_removed_before_gpu_compilation() {
        let mut metadata=0;
        for original in SOURCES {
            metadata+=original.lines().filter(|l|l.trim_start().starts_with("#pragma parameter")).count();
            let gpu=shader_source(original);
            assert!(!gpu.contains("#pragma parameter"));
            assert!(gpu.contains("void main()"));
            assert!(gpu.contains("uniform"));
            let expected=original.lines().filter(|l|!l.trim_start().starts_with("#pragma parameter")).collect::<Vec<_>>().join("\n");
            assert_eq!(gpu,expected,"only host metadata may be stripped");
        }
        assert_eq!(metadata,5);
        assert_eq!(PARAMETERS,[("darken_screen",1.0),("BORDERMULT",10.0),("GBAGAMMA",0.0),("BRIGHTEN_SCANLINES",12.0),("BRIGHTEN_LCD",5.0)]);
    }
    #[test]
    fn metadata_parser_handles_crlf_and_tabs_but_keeps_glsl_directives() {
        assert_eq!(shader_source(" #pragma\tparameter X \"Display label\" 1 0 2 1\r\n#define X 1\r\n#pragma optimize(on)\r\n"),"#define X 1\n#pragma optimize(on)");
    }
}
