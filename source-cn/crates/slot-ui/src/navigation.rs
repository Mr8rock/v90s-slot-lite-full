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
    line(&mut face,f,"按首字母跳转",30.0,30.0,[245,245,245]);
    for i in 0..26 {
        let x=80+(i%7)*82;let y=108+(i/7)*64;
        let selected=i==index as usize;
        if selected { for yy in y..y+50 {for xx in x..x+64 {let p=(yy*720+xx)*4;face.rgba[p..p+4].copy_from_slice(&[73,78,99,255]);}} }
        let mut glyph=blank(64,50,[0,0,0,0]);
        line(&mut glyph,f,&((b'A'+i as u8) as char).to_string(),32.0,5.0,if available[i]{[245,245,245]}else{[100,103,115]});
        for yy in 0..50 {for xx in 0..64 {let a=(yy*64+xx)*4;let b=((y+yy)*720+x+xx)*4;if glyph.rgba[a+3]>0 {face.rgba[b..b+4].copy_from_slice(&glyph.rgba[a..a+4]);}}}
    }
    line(&mut face,f,if available[index as usize]{"方向键选择   A 跳转   B / X 返回"}else{"该字母暂无游戏   B / X 返回"},22.0,407.0,[200,202,210]);
    face
}

/// Actual input bindings; shoulder combinations are stated in the default layout.
pub const HELP: &[&str] = &[
"主界面：左右选游戏，上下跳字母组",
"主界面：X 字母检索；A 启动游戏",
"主界面：M 设置；L1 / R1 切换 GBA / GB / GBC",
"主界面：L2 收藏夹；R2 最近游玩",
"主界面：Y 收藏 / 取消收藏当前游戏",
"按键设置：M → 按键与快捷键",
"最近游玩：M → 通用设置 → 最近游玩",
"主界面：START 选择模拟核心",
"主界面：长按 A 半秒，从游戏开头启动",
"游戏中：M 打开菜单（相册、金手指、快捷键）",
"游戏中：长按 M 一秒退出游戏",
"游戏中：M → 即时存档相册 → A",
"SELECT + R1 即时存档；SELECT + L1 读最新档",
"存档相册：左右选择，A 读档，B 返回",
"存档相册：Y 删除，X 撤销删除（30秒内）",
"按住 L2 倒带（需先在设置开启）",
"按住 R2 快进；双击锁定，再按解除",
"SELECT + 上 / 下：提高 / 降低亮度",
"SELECT + 左 / 右：降低 / 提高蓝光过滤",
"SELECT + A / B：下一个 / 上一个着色器",
"SELECT + Y：开关色彩校正",
"SELECT + L2 / R2：上一个 / 下一个 GB 调色板",
"音量加 / 减调音量；同时按切换静音",
"SELECT + 音量加或减：切换静音",
"SELECT + M：联机菜单（需要游戏支持）",
"X / Y：A / B 连发（需开启连发）",
"短按电源：休眠 / 唤醒；长按一秒打开电源菜单",
"合盖休眠，开盖唤醒；超时按设置关机",
"电源菜单：上下选重启 / 关机，A 确认，B 返回",
"SELECT 组合：按住后在0.6秒内按另一键",
"交换肩键：上述 L1/R1 与 L2/R2 一并互换",
"XY替代LR：X=L，Y=R；自动关闭连发",
"同时启用：L2或X=L，R2或Y=R；L1/R1倒带快进",
"金手指：上下选择，A 开关，左右翻页，B 返回",
"金手指默认关闭；重进游戏需开启；gpSP最多20项",
];
pub fn panel(title:&str, rows:&[String], selected:usize)->UndoFace {
    let mut face=blank(720,480,[15,16,20,255]);
    let f=crate::text::label_font().unwrap_or_else(||font());
    line(&mut face,f,title,28.0,12.0,[245,245,245]);
    if rows.is_empty() {
        line(&mut face,f,"暂无即时存档",28.0,210.0,[200,202,210]);
        line(&mut face,f,"B 返回",20.0,445.0,[220,222,230]);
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
    line(&mut face,f,&format!("第 {} / {} 页 · 左右翻页",start/6+1,rows.len().max(1).div_ceil(6)),20.0,411.0,[180,185,200]);
    line(&mut face,f,"上下选择   A 确认 / 开关   B 返回",20.0,445.0,[220,222,230]);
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
        line(&mut face,f,&format!("第 {} / {} 页",selected/6+1,rows.len().max(1).div_ceil(6)),20.0,411.0,[180,185,200]);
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
