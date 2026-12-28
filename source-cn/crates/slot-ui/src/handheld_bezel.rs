use slot_gfx::{GameLayout, OUT_H, OUT_W};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandheldBezel {
    SquareGb,
    SquareGbFit,
    SquareGbc,
    SquareGbcFit,
    SquareGba,
    VerticalGb,
    VerticalGbc,
    VerticalGba,
}

impl HandheldBezel {
    pub(crate) fn png(self) -> &'static [u8] {
        use HandheldBezel::*;
        match self {
            SquareGb => include_bytes!("../../../assets/panels/square-gb.png"),
            SquareGbFit => include_bytes!("../../../assets/panels/square-gb-fit.png"),
            SquareGbc => include_bytes!("../../../assets/panels/square-gbc.png"),
            SquareGbcFit => include_bytes!("../../../assets/panels/square-gbc-fit.png"),
            SquareGba => include_bytes!("../../../assets/panels/square-gba.png"),
            VerticalGb => include_bytes!("../../../assets/panels/vertical-gb.png"),
            VerticalGbc => include_bytes!("../../../assets/panels/vertical-gbc.png"),
            VerticalGba => include_bytes!("../../../assets/panels/vertical-gba.png"),
        }
    }

    pub fn layout(self) -> GameLayout {
        use HandheldBezel::*;
        let (pw, ph, x, y, w, h) = match self {
            SquareGb => (720., 720., 120., 144., 480., 432.),
            SquareGbc => (720., 720., 40., 72., 640., 576.),
            SquareGbFit | SquareGbcFit => (720., 720., 0., 36., 720., 648.),
            SquareGba => (720., 720., 0., 120., 720., 480.),
            VerticalGb | VerticalGbc => (640., 480., 80., 24., 480., 432.),
            VerticalGba => (640., 480., 0., 0., 640., 427.),
        };
        let sx = OUT_W as f32 / pw;
        let sy = OUT_H as f32 / ph;
        GameLayout {
            panel: true,
            rect: [x * sx, y * sy, w * sx, h * sy],
        }
    }
}
