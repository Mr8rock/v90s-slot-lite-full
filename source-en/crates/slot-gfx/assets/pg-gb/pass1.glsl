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
float a(vec2 offset){return texture2D(Source,clamp(v_uv+offset*Texel,vec2(0.0),vec2(1.0)-2.0*Texel)).a;}
void main(){
 vec4 c=texture2D(Source,v_uv);
 if(c.a==0.0){
  bool horizontal=(a(vec2(-1.0,0.0))==0.0 && a(vec2(1.0,0.0))==0.0);
  bool vertical=(a(vec2(0.0,-1.0))==0.0 && a(vec2(0.0,1.0))==0.0);
  if(horizontal && vertical) c.a=(a(vec2(-1.0,-1.0))+a(vec2(1.0,-1.0))+a(vec2(-1.0,1.0))+a(vec2(1.0,1.0)))*0.25;
  else if(horizontal) c.a=(a(vec2(0.0,-1.0))+a(vec2(0.0,1.0)))*0.5;
  else if(vertical) c.a=(a(vec2(-1.0,0.0))+a(vec2(1.0,0.0)))*0.5;
  c.a*=mix(0.76,0.6,Mono);
 }
 FRAG_COLOR=c;
}
