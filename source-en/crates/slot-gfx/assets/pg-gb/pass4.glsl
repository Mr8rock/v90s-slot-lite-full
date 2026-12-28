// Gameboy Classic Shader v0.2.2 GLES2 port. Copyright (C) 2013 Harlequin.
// Derived from libretro/slang-shaders handheld/console-border. GPL-3.0-or-later.
// See licenses/pg-gb-GPL-3.0.txt and UPSTREAM.json.
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 v_uv;
uniform sampler2D Source;
uniform vec3 Foreground, Background;
uniform vec4 Pic, SourceRect;
uniform vec2 Texel;
uniform float Mono, Brightness;
uniform sampler2D Matrix;
void main(){
 vec2 uv=(floor(v_uv/Texel)+0.5)*Texel;
 vec2 shift=vec2(mix(-1.5,-2.0,Mono),1.5)*Texel;
 vec4 foreground=texture2D(Matrix,uv);
 vec4 shadows=texture2D(Source,clamp(v_uv-shift,vec2(0.0),vec2(1.0)));
 vec4 background=vec4(clamp(Background+vec3(1.0/255.0),0.0,1.0),1.0);
 float contrast=mix(0.70,0.85,Mono);
 vec4 color=shadows*shadows.a*contrast*0.90+background*(1.0-shadows.a*contrast*0.90);
 color=foreground*foreground.a*(1.0-foreground.a*foreground.a*contrast)+color*(mix(0.85,0.90,Mono)-foreground.a*contrast*mix(0.90,0.95,Mono));
 FRAG_COLOR=vec4(color.rgb,1.0);
}
