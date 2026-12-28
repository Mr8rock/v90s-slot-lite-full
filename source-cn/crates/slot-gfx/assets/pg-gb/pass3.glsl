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
#define AXIS vec2(0.0,1.0)
vec4 sample_at(vec2 d){return texture2D(Source,clamp(v_uv+d,vec2(0.0),vec2(1.0)-Texel));}
void main(){
 vec2 axis=AXIS*Texel;
 vec4 c=sample_at(vec2(0.0))*0.13;
 c.a+=(sample_at(axis).a+sample_at(-axis).a)*0.13;
 c.a+=(sample_at(2.0*axis).a+sample_at(-2.0*axis).a)*0.11;
 c.a+=(sample_at(3.0*axis).a+sample_at(-3.0*axis).a)*0.07;
 c.a+=(sample_at(4.0*axis).a+sample_at(-4.0*axis).a)*0.03;
 FRAG_COLOR=c;
}
