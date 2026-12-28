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
uniform sampler2D History0, History1, History2, History3, History4, History5, History6;
void main() {
 vec2 uv=Pic.xy+v_uv*Pic.zw;
 vec3 rgb=1.0-texture2D(Source,uv).rgb;
 rgb+=(1.0-texture2D(History0,uv).rgb-rgb)*0.2;
 rgb+=(1.0-texture2D(History1,uv).rgb-rgb)*0.04;
 rgb+=(1.0-texture2D(History2,uv).rgb-rgb)*0.008;
 rgb+=(1.0-texture2D(History3,uv).rgb-rgb)*0.0016;
 rgb+=(1.0-texture2D(History4,uv).rgb-rgb)*0.00032;
 rgb+=(1.0-texture2D(History5,uv).rgb-rgb)*0.000064;
 rgb+=(1.0-texture2D(History6,uv).rgb-rgb)*0.0000128;
 vec2 cell=mod(v_uv*vec2(160.0,144.0),1.0);
 float dot_on=float(cell.x>1.0/3.0 && cell.y>1.0/3.0);
 float alpha=(rgb.r+rgb.g+rgb.b)/mix(2.7,3.5,Mono)+dot_on*mix(0.05,0.03,Mono);
 FRAG_COLOR=vec4(Foreground,alpha*dot_on);
}
