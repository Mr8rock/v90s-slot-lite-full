use std::path::{Path, PathBuf};

use slot_store::Platform;

pub const BEZELS: &str = "System/bezels";
pub const GAME_BEZELS: &str = "Bezels";

pub fn list(root: &Path, platform: Platform) -> Vec<String> {
    let dir = root.join(GAME_BEZELS).join(platform.dir_name());
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| !slot_store::is_hidden(p))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .filter_map(|p| Some(p.file_name()?.to_str()?.to_owned()))
        .collect();
    files.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    files
}

fn dims(path: &Path) -> Option<(u32, u32)> {
    if !path.extension()?.eq_ignore_ascii_case("png") {
        return None;
    }
    let (w, h) = path.file_stem()?.to_str()?.split_once('x')?;
    let (w, h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

pub fn pick(root: &Path, panel: (u32, u32)) -> Option<PathBuf> {
    let mut fits: Vec<((u32, u32), PathBuf)> = std::fs::read_dir(root.join(BEZELS))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| !slot_store::is_hidden(p))
        .filter_map(|p| Some((dims(&p)?, p)))
        .filter(|((w, h), _)| {
            u64::from(*w) * u64::from(panel.1) == u64::from(*h) * u64::from(panel.0)
        })
        .collect();
    fits.sort_by_key(|((w, _), p)| (w.abs_diff(panel.0), p.clone()));
    fits.into_iter().next().map(|(_, p)| p)
}

/// Matte moulded surround. The transparent opening shares the physical viewport bounds.
pub fn console_border(w:u32,h:u32,(left,top,pw,ph):(u32,u32,u32,u32),fc:bool)->Vec<u8>{
    let mut rgba=vec![0;(w*h*4) as usize];
    let right=left+pw;
    let bottom=top+ph;
    for y in 0..h {for x in 0..w {
        let dx=left.saturating_sub(x).max((x+1).saturating_sub(right));
        let dy=top.saturating_sub(y).max((y+1).saturating_sub(bottom));
        let distance=dx.max(dy);
        if distance==0 {continue;}
        let shade=match distance {1=>9,2=>45,3=>34,_=>26+((h-y)*3/h) as u8};
        let colour=if x+10<left && x+38>=left && y==h/2 {
            if fc {[127,76,70,255]} else {[102,115,125,255]}
        } else {[shade,shade+1,shade+2,255]};
        let i=((y*w+x)*4) as usize;
        rgba[i..i+4].copy_from_slice(&colour);
    }}
    rgba
}
