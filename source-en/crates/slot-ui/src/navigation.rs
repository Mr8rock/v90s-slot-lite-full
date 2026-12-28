use fontdue::Font;
use crate::plate::UndoFace;

fn font() -> &'static Font {
    crate::text::label_font().expect("embedded Chinese font")
}
fn glyph_font(primary: &Font, ch: char) -> &Font {
    if primary.lookup_glyph_index(ch) != 0 { primary } else { crate::text::fallback_font().unwrap_or(primary) }
}
fn blank(w:u32,h:u32,colour:[u8;4])->UndoFace {
    UndoFace { rgba: colour.repeat((w*h) as usize), w, h }
}
fn line(face:&mut UndoFace, font:&Font, text:&str, px:f32, top:f32, colour:[u8;3]) {
    let width:f32=text.chars().map(|c|glyph_font(font,c).metrics(c,px).advance_width).sum();
    let mut x=(face.w as f32-width)/2.0;
    for ch in text.chars() {
        let (m,coverage)=glyph_font(font,ch).rasterize(ch,px);
        for y in 0..m.height { for xx in 0..m.width {
            let dx=x.round() as i32+m.xmin+xx as i32;
            let dy=top as i32+px as i32-m.ymin-m.height as i32+y as i32;
            if dx<0||dy<0||dx>=face.w as i32||dy>=face.h as i32 {continue;}
            let a=coverage[y*m.width+xx];if a==0 {continue;}
            let i=((dy as u32*face.w+dx as u32)*4) as usize;
            for c in 0..3 {face.rgba[i+c]=((colour[c] as u32*a as u32+face.rgba[i+c] as u32*(255-a as u32))/255) as u8;}
            face.rgba[i+3]=face.rgba[i+3].max(a);
        }}
        x+=m.advance_width;
    }
}
pub fn title(text:&str)->UndoFace {
    let f=font(); let mut face=blank(664,76,[0,0,0,0]);
    let mut px=32.0;
    while px>16.0 && text.chars().map(|c|glyph_font(f,c).metrics(c,px).advance_width).sum::<f32>()>650.0 {px-=1.0;}
    let mut lines=vec![String::new()];let mut width=0.0;
    for c in text.chars() {
        let advance=glyph_font(f,c).metrics(c,px).advance_width;
        if width+advance>650.0 && lines.len()<2 {lines.push(String::new());width=0.0;}
        if width+advance>650.0 {break;}
        lines.last_mut().unwrap().push(c);width+=advance;
    }
    let top=(76.0-(px+3.0)*lines.len() as f32)/2.0;
    for (i,s) in lines.iter().enumerate(){line(&mut face,f,s,px,top+i as f32*(px+3.0),[245,245,245]);}
    face
}
pub fn picker(index:u8, available:[bool;26])->UndoFace {
    let mut face=blank(720,480,[15,16,20,255]);
    let f=crate::text::label_font().unwrap_or_else(||font());
    line(&mut face,f,"Jump to Letter",30.0,30.0,[245,245,245]);
    for i in 0..26 {
        let x=80+(i%7)*82;let y=108+(i/7)*64;
        let selected=i==index as usize;
        if selected { for yy in y..y+50 {for xx in x..x+64 {let p=(yy*720+xx)*4;face.rgba[p..p+4].copy_from_slice(&[73,78,99,255]);}} }
        let mut glyph=blank(64,50,[0,0,0,0]);
        line(&mut glyph,f,&((b'A'+i as u8) as char).to_string(),32.0,5.0,if available[i]{[245,245,245]}else{[100,103,115]});
        for yy in 0..50 {for xx in 0..64 {let a=(yy*64+xx)*4;let b=((y+yy)*720+x+xx)*4;if glyph.rgba[a+3]>0 {face.rgba[b..b+4].copy_from_slice(&glyph.rgba[a..a+4]);}}}
    }
    line(&mut face,f,if available[index as usize]{"D-pad Select   A Jump   B / X Back"}else{"No games for this letter   B / X Back"},22.0,407.0,[200,202,210]);
    face
}

/// Actual input bindings; shoulder combinations are stated in the default layout.
pub const HELP: &[&str] = &[
"Main: L/R Pick game, U/D Jump letter group",
"Main: X Letter search; A Start game",
"Main: M Settings; L1 / R1 switch GBA / GB / GBC",
"Main: L2 Favorites; R2 Recents",
"Main: Y Favorite / Unfavorite current game",
"Controls: M → Buttons & Shortcuts",
"Recents: M → General → Recents",
"Main: START Select core",
"Main: Hold A for 0.5 s to start from the beginning",
"In-game: M opens menu (States, Cheats, Shortcuts)",
"In-game: hold M for 1 s to exit",
"In-game: M → Save States → A",
"SELECT + R1 Save State; SELECT + L1 Load latest",
"Save Gallery: L/R Select, A Load, B Back",
"Save Gallery: Y Delete, X Undo (within 30 s)",
"Hold L2 to Rewind (enable in Settings first)",
"Hold R2 to Fast Forward; double-tap to latch, tap to release",
"SELECT + Up / Down: Increase / Decrease brightness",
"SELECT + Left / Right: Decrease / Increase blue light filter",
"SELECT + A / B: Next / Previous shader",
"SELECT + Y: Toggle color correction",
"SELECT + L2 / R2: Previous / Next GB palette",
"Vol+ / Vol- adjust volume; press both to mute",
"SELECT + Vol+ / Vol-: Toggle mute",
"SELECT + M: Link menu (game support required)",
"X / Y: A / B Turbo (when turbo enabled)",
"Tap Power: Sleep / Wake; hold 1 s for Power Menu",
"Close lid to sleep, open to wake; timeout powers off per settings",
"Power Menu: U/D Reboot / Power Off, A Confirm, B Back",
"SELECT chords: hold SELECT, then press another key within 0.6 s",
"Swap shoulders: L1/R1 and L2/R2 above are swapped together",
"XY as LR: X=L, Y=R; turbo disabled automatically",
"Both enabled: L2 or X = L, R2 or Y = R; L1/R1 Rewind/Fast Forward",
"Cheats: U/D Select, A Toggle, L/R Page, B Back",
"Cheats off by default; re-enable on relaunch; gpSP max 20",
];
pub fn panel(title:&str, rows:&[String], selected:usize)->UndoFace {
    let mut face=blank(720,480,[15,16,20,255]);
    let f=crate::text::label_font().unwrap_or_else(||font());
    line(&mut face,f,title,28.0,12.0,[245,245,245]);
    if rows.is_empty() {
        line(&mut face,f,"No save states yet",28.0,210.0,[200,202,210]);
        line(&mut face,f,"B Back",20.0,445.0,[220,222,230]);
        return face;
    }
    let start=selected/6*6;
    for (i,text) in rows.iter().enumerate().skip(start).take(6) {
        let y=64+(i-start)*56;
        if i==selected {for yy in y..y+54 {for xx in 18..702 {let p=(yy*720+xx)*4;face.rgba[p..p+4].copy_from_slice(&[54,61,81,255]);}}}
        let mut lines=vec![String::new()];let mut width=0.0;
        for c in text.chars() {
            let advance=glyph_font(f,c).metrics(c,22.0).advance_width;
            if width+advance>660.0 {if lines.len()==2 {lines.last_mut().unwrap().push('…');break;} lines.push(String::new());width=0.0;}
            lines.last_mut().unwrap().push(c);width+=advance;
        }
        for (j,text) in lines.iter().enumerate() {line(&mut face,f,text,22.0,(y+2+j*25) as f32,[240,240,240]);}
    }
    line(&mut face,f,&format!("Page {} / {} · L/R Page",start/6+1,rows.len().max(1).div_ceil(6)),20.0,411.0,[180,185,200]);
    line(&mut face,f,"Up/Down Select   A Confirm / Toggle   B Back",20.0,445.0,[220,222,230]);
    face
}

// Same title font, wrapping, size and vertical layout as the confirmed R11 release.
pub fn title_line(text: &str) -> UndoFace {
    let mut face = title(text);
    let original = face.rgba.clone();
    // Two-pixel black stroke beneath the glyphs, without changing the R11 layout.
    for y in 0..face.h as i32 { for x in 0..face.w as i32 {
        let i = ((y as u32 * face.w + x as u32) * 4) as usize;
        let fill = original[i+3] as u32;
        let mut stroke = fill;
        for dy in -2i32..=2 { for dx in -2i32..=2 {
            if dx*dx + dy*dy > 4 { continue; }
            let (sx,sy) = (x+dx,y+dy);
            if sx>=0 && sy>=0 && sx<face.w as i32 && sy<face.h as i32 {
                stroke = stroke.max(original[((sy as u32*face.w+sx as u32)*4+3) as usize] as u32);
            }
        }}
        let alpha = fill + (stroke*(255-fill)+127)/255;
        if alpha>0 {
            for c in 0..3 { face.rgba[i+c] = ((original[i+c] as u32*fill+alpha/2)/alpha) as u8; }
            face.rgba[i+3] = alpha as u8;
        }
    }}
    face
}

pub fn panel_with_footer(title:&str,rows:&[String],selected:usize,footer:Option<&str>)->UndoFace {
    let mut face=panel(title,rows,selected);
    if let Some(footer)=footer {
        for y in 408..480 {for x in 0..720 {let i=(y*720+x)*4;face.rgba[i..i+4].copy_from_slice(&[15,16,20,255]);}}
        let f=crate::text::label_font().unwrap_or_else(||font());
        line(&mut face,f,&format!("Page {} / {}",selected/6+1,rows.len().max(1).div_ceil(6)),20.0,411.0,[180,185,200]);
        let mut px=19.0;while px>12.0&&footer.chars().map(|c|glyph_font(f,c).metrics(c,px).advance_width).sum::<f32>()>690.0 {px-=1.0;}
        line(&mut face,f,footer,px,445.0,[220,222,230]);
    }face
}

/// Unwrapped text strip for a clipped, horizontally scrolling game title.
pub fn grid_text(text: &str, px:f32, ink:[u8;3]) -> UndoFace {
    let font=font();
    let width=text.chars().map(|ch|glyph_font(font,ch).metrics(ch,px).advance_width).sum::<f32>().ceil() as u32;
    let mut face=blank((width+4).clamp(1,4096),px.ceil() as u32+10,[0,0,0,0]);
    let mut pen=2.0_f32;
    for ch in text.chars(){
        let (m,alpha)=glyph_font(font,ch).rasterize(ch,px);
        let left=pen.round() as i32+m.xmin;
        let top=px.ceil() as i32+3-m.ymin-m.height as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let dx=left+x as i32;let dy=top+y as i32;
                if dx<0 || dy<0 || dx>=face.w as i32 || dy>=face.h as i32 {continue;}
                let a=alpha[y*m.width+x];
                if a>0 {let i=4*(dy as usize*face.w as usize+dx as usize);face.rgba[i..i+4].copy_from_slice(&[ink[0],ink[1],ink[2],a]);}
            }
        }
        pen+=m.advance_width;
    }
    face
}
