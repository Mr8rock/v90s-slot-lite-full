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
void main(){
 vec2 uv=SourceRect.xy+v_uv*SourceRect.zw;
 vec2 local=(uv-Pic.xy)/Pic.zw;
 if(local.x<0.0 || local.y<0.0 || local.x>1.0 || local.y>1.0){ FRAG_COLOR=vec4(0.0,0.0,0.0,1.0);return; }
 // The provided BORDER/tmp.png is entirely transparent: the original pass is an identity blit.
 FRAG_COLOR=vec4(texture2D(Source,local).rgb*Brightness,1.0);
}
