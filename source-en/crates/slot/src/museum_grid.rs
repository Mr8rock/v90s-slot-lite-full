use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Instant;

use slot_gfx::{Compositor, Draw, TexId};
use slot_store::Cart;
use slot_ui::{cart_face_with, navigation::grid_text, CartFace, UndoFace};

use crate::label_cache::label_art;
use crate::museum_job::{Job, COLUMNS, PAGE_SIZE, ROWS};

#[derive(Default)]
struct Texture {
    id: Option<TexId>,
    w: f32,
    h: f32,
}
impl Texture {
    fn load(&mut self, c: &mut Compositor, w: u32, h: u32, rgba: &[u8]) {
        if let Some(id) = self.id {
            c.update_texture(id, w, h, rgba);
        } else {
            self.id = Some(c.create_texture(w, h, rgba));
        }
        self.w = w as f32;
        self.h = h as f32;
    }
    fn text(&mut self, c: &mut Compositor, face: UndoFace) {
        self.load(c, face.w, face.h, &face.rgba);
    }
    fn draw(&self, out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32) {
        if let Some(tex) = self.id {
            out.push(Draw::Tex {
                x,
                y,
                w,
                h,
                tex,
                alpha: 1.0,
            });
        }
    }
}
#[derive(Default)]
struct Cell {
    art: Texture,
    title: Texture,
    ready: bool,
}

struct Request {
    generation: u64,
    root: PathBuf,
    carts: Vec<Cart>,
}
struct Loaded {
    generation: u64,
    index: usize,
    face: CartFace,
}

pub(crate) struct Grid {
    generation: Arc<AtomicU64>,
    requests: mpsc::Sender<Request>,
    loaded: mpsc::Receiver<Loaded>,
    cells: [Cell; PAGE_SIZE],
    page: Option<usize>,
    focus: Option<usize>,
    since: Instant,
    heading: Texture,
    footer: Texture,
    status: Texture,
    status_key: String,
}
impl Default for Grid {
    fn default() -> Self {
        let (requests, rx) = mpsc::channel::<Request>();
        let (tx, loaded) = mpsc::sync_channel(6);
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        std::thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                for (index, cart) in job.carts.into_iter().enumerate() {
                    if current.load(Ordering::Relaxed) != job.generation {
                        break;
                    }
                    let face = cart_face_with(&cart, label_art(&job.root, &cart));
                    if tx
                        .send(Loaded {
                            generation: job.generation,
                            index,
                            face,
                        })
                        .is_err()
                    {
                        return;
                    }
                }
            }
        });
        Self {
            generation,
            requests,
            loaded,
            cells: Default::default(),
            page: None,
            focus: None,
            since: Instant::now(),
            heading: Texture::default(),
            footer: Texture::default(),
            status: Texture::default(),
            status_key: String::new(),
        }
    }
}
fn rect(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) {
    out.push(Draw::Rect { x, y, w, h, colour });
}
fn scroll_offset(overflow: f32, seconds: f32) -> f32 {
    if overflow <= 0.0 {
        return 0.0;
    }
    let travel = overflow / 42.0;
    let t = seconds % (2.0 * travel + 1.6);
    if t < 0.8 {
        0.0
    } else if t < 0.8 + travel {
        (t - 0.8) * 42.0
    } else if t < 1.6 + travel {
        overflow
    } else {
        (2.0 * travel + 1.6 - t) * 42.0
    }
}
impl Grid {
    pub fn close(&mut self) {
        if self.page.take().is_some() {
            self.generation.fetch_add(1, Ordering::Relaxed);
            self.focus = None;
        }
        while self.loaded.try_recv().is_ok() {}
    }
    pub fn draw(&mut self, job: &Job, width: f32, c: &mut Compositor, out: &mut Vec<Draw>) {
        let page = job.cursor / PAGE_SIZE;
        if self.page != Some(page) {
            let generation = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
            self.page = Some(page);
            for (cell, g) in self.cells.iter_mut().zip(job.page()) {
                cell.ready = false;
                cell.title
                    .text(c, grid_text(&g.cart.stem, 17.0, [238, 241, 240]));
            }
            let _ = self.requests.send(Request {
                generation,
                root: job.root().to_owned(),
                carts: job.page().iter().map(|g| g.cart.clone()).collect(),
            });
        }
        while let Ok(item) = self.loaded.try_recv() {
            if item.generation == self.generation.load(Ordering::Relaxed) {
                let cell = &mut self.cells[item.index];
                cell.art.load(c, item.face.w, item.face.h, &item.face.rgba);
                cell.ready = true;
            }
        }
        if self.focus != Some(job.cursor) {
            self.since = Instant::now();
            self.focus = Some(job.cursor);
        }
        if self.heading.id.is_none() {
            self.heading
                .text(c, grid_text("Select paired games", 26.0, [240, 243, 240]));
            self.footer.text(
                c,
                grid_text(
                    "A Select   L/R Jump   START Pair   B Back",
                    17.0,
                    [185, 199, 192],
                ),
            );
        }
        let status = format!(
            "{}   {}/{}   {} selected",
            slot_store::initial(&job.page()[job.cursor % PAGE_SIZE].cart.stem),
            page + 1,
            job.len().div_ceil(PAGE_SIZE),
            job.count()
        );
        if self.status_key != status {
            self.status
                .text(c, grid_text(&status, 18.0, [147, 219, 187]));
            self.status_key = status;
        }
        let bg = [0.055, 0.071, 0.077, 1.0];
        let card = [0.105, 0.13, 0.14, 1.0];
        let accent = [0.46, 0.86, 0.68, 1.0];
        rect(out, 0., 0., width, 480., bg);
        self.heading
            .draw(out, 20., 13., self.heading.w, self.heading.h);
        self.status.draw(
            out,
            width - 20. - self.status.w,
            22.,
            self.status.w,
            self.status.h,
        );
        let gap = 8.;
        let top = 56.;
        let bottom = 430.;
        let cw = (width - 32. - (COLUMNS - 1) as f32 * gap) / COLUMNS as f32;
        let ch = (bottom - top - (ROWS - 1) as f32 * gap) / ROWS as f32;
        let art_height = ch - 35.;
        for (i, g) in job.page().iter().enumerate() {
            let x = 16. + (i % COLUMNS) as f32 * (cw + gap);
            let y = top + (i / COLUMNS) as f32 * (ch + gap);
            let focused = i == job.cursor % PAGE_SIZE;
            rect(
                out,
                x,
                y,
                cw,
                ch,
                if focused {
                    accent
                } else {
                    [0.20, 0.24, 0.24, 1.0]
                },
            );
            let edge = if focused { 3. } else { 1. };
            rect(
                out,
                x + edge,
                y + edge,
                cw - 2. * edge,
                ch - 2. * edge,
                card,
            );
            let cell = &self.cells[i];
            if cell.ready {
                let scale = ((cw - 12.) / cell.art.w).min(art_height / cell.art.h);
                let (w, h) = (scale * cell.art.w, scale * cell.art.h);
                cell.art
                    .draw(out, x + (cw - w) / 2., y + 5. + (art_height - h) / 2., w, h);
            }
            let bx = x + cw - 23.;
            let by = y + 5.;
            rect(
                out,
                bx,
                by,
                18.,
                18.,
                if g.selected {
                    accent
                } else {
                    [0.53, 0.58, 0.56, 1.]
                },
            );
            if g.selected {
                for k in 0..4 {
                    rect(out, bx + 3. + k as f32, by + 8. + k as f32, 2., 2., bg);
                }
                for k in 0..7 {
                    rect(out, bx + 7. + k as f32, by + 11. - k as f32, 2., 2., bg);
                }
            } else {
                rect(out, bx + 2., by + 2., 14., 14., card);
            }
            let tw = cell.title.w;
            let visible = (cw - 10.).min(tw);
            let offset = if focused {
                scroll_offset(tw - visible, self.since.elapsed().as_secs_f32())
            } else {
                0.
            };
            if let Some(tex) = cell.title.id {
                out.push(Draw::Part {
                    x: x + (cw - visible) / 2.,
                    y: y + ch - 27.,
                    w: visible,
                    h: cell.title.h,
                    tex,
                    alpha: 1.,
                    uv: [offset / tw, 0., visible / tw, 1.],
                });
            }
        }
        self.footer.draw(
            out,
            (width - self.footer.w) / 2.,
            439.,
            self.footer.w,
            self.footer.h,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marquee_holds_both_ends_and_resets() {
        assert_eq!(scroll_offset(0.,3.),0.);
        assert_eq!(scroll_offset(84.,0.6),0.);
        assert!((scroll_offset(84.,1.8)-42.).abs()<0.001);
        assert_eq!(scroll_offset(84.,3.1),84.);
        assert!((scroll_offset(84.,4.6)-42.).abs()<0.001);
    }
}


