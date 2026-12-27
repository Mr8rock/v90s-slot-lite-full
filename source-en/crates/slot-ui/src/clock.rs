use slot_gfx::{Canvas, Draw, TexId, OUT_H};
use slot_store::{
    civil_from_days, days_from_civil, days_in_month, parse_stamp, Zone,
};

use crate::plate::{blit, centred_hints, hint_width, UndoFace, HINT_H, LEGEND_GAP};
use crate::text;

const DAY: i64 = 86_400;

const YEAR_MIN: i64 = 2000;
const YEAR_MAX: i64 = 2099;

const INK: [u8; 3] = [0xf6, 0xf4, 0xef];
const BACKDROP: [f32; 4] = [0.06, 0.06, 0.07, 1.0];


const CELLS: [u32; 13] = [76, 14, 40, 14, 40, 14, 78, 12, 42, 12, 145, 10, 86];
const FIELD_CELL: [usize; 7] = [0, 2, 4, 6, 8, 10, 12];

const PICKER_H: u32 = 44;
const PICKER_PX: f32 = 30.0;
const PICKER_MIN_PX: f32 = 12.0;
const CARET_H: f32 = 4.0;
const CARET_GAP: f32 = 6.0;
const HINT_DROP: f32 = 48.0;

const SET_CLOCK_KEY: &str = "A";
const SET_CLOCK_LABEL: &str = "Set Time";

pub fn clock_label(stamp: &str) -> String {
    parse_stamp(stamp).map(hhmm).unwrap_or_default()
}

pub fn hhmm(secs: i64) -> String {
    let rem = secs.rem_euclid(DAY);
    format!("{:02}:{:02}", rem / 3600, rem / 60 % 60)
}

pub fn display_time(secs: i64, clock_24h: bool) -> String {
    if clock_24h { return hhmm(secs); }
    let hour = secs.rem_euclid(DAY) / 3600;
    let minute = secs.rem_euclid(3600) / 60;
    format!("{} {}:{minute:02}", if hour < 12 { "AM" } else { "PM" }, (hour + 11) % 12 + 1)
}

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

pub fn date_time_text(secs: i64) -> String {
    date_time_text_in(secs, true)
}

pub fn date_time_text_in(secs: i64, clock_24h: bool) -> String {
    let (_, month, day) = civil_from_days(secs.div_euclid(DAY));
    let name = MONTHS
        .get((month - 1) as usize)
        .copied()
        .unwrap_or_default();
    format!("{name} Day {day} {}", display_time(secs, clock_24h))
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Field {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Offset,
    Clock,
}

impl Field {
    pub const ALL: [Field; 7] = [
        Field::Year,
        Field::Month,
        Field::Day,
        Field::Hour,
        Field::Minute,
        Field::Offset,
        Field::Clock,
    ];
}

#[derive(Clone, Debug)]
pub struct ClockPicker {
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    legacy_offset: i64,
    zone: Option<Zone>,
    clock_24h: bool,
    cursor: usize,
}

impl ClockPicker {
    pub fn from_secs(secs: i64) -> Self {
        let (year, month, day) = civil_from_days(secs.div_euclid(DAY));
        let rem = secs.rem_euclid(DAY);
        ClockPicker {
            year: year.clamp(YEAR_MIN, YEAR_MAX),
            month,
            day,
            hour: rem / 3600,
            minute: rem / 60 % 60,
            legacy_offset: 0,
            zone: None,
            clock_24h: true,
            cursor: 0,
        }
    }

    pub fn local(utc: i64, offset_min: i16) -> Self {
        let offset = i64::from(offset_min);
        ClockPicker {
            legacy_offset: offset,
            ..ClockPicker::from_secs(utc + offset * 60)
        }
    }

    pub fn in_zone(utc: i64, zone: Option<Zone>, legacy_offset: i16, clock_24h: bool) -> Self {
        Self { zone, clock_24h, ..Self::local(utc, zone.map_or(legacy_offset, |z| z.offset_min(utc) as i16)) }
    }

    pub fn zone(&self) -> Option<Zone> { self.zone }
    pub fn clock_24h(&self) -> bool { self.clock_24h }

    pub fn from_ymd(year: i64, month: i64, day: i64) -> Self {
        ClockPicker {
            year: year.clamp(YEAR_MIN, YEAR_MAX),
            month,
            day,
            hour: 0,
            minute: 0,
            legacy_offset: 0,
            zone: None,
            clock_24h: true,
            cursor: 0,
        }
    }

    pub fn secs(&self) -> i64 {
        let local = days_from_civil(self.year, self.month, self.day) * DAY
            + self.hour * 3600
            + self.minute * 60;
        self.zone.map_or(local - self.legacy_offset * 60, |zone| zone.utc(local))
    }

    pub fn offset_min(&self) -> i64 {
        self.zone.map_or(self.legacy_offset, |zone| zone.offset_min(self.secs()))
    }

    pub fn month(&self) -> i64 {
        self.month
    }

    pub fn day(&self) -> i64 {
        self.day
    }

    pub fn cursor(&self) -> Field {
        Field::ALL[self.cursor]
    }

    pub fn field(&mut self, field: Field) {
        self.cursor = Field::ALL.iter().position(|f| *f == field).unwrap_or(0);
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(Field::ALL.len() - 1);
    }

    pub fn up(&mut self) {
        self.step(1);
    }

    pub fn down(&mut self) {
        self.step(-1);
    }

    fn step(&mut self, by: i64) {
        match self.cursor() {
            Field::Year => self.year = wrap(self.year + by, YEAR_MIN, YEAR_MAX),
            Field::Month => self.month = wrap(self.month + by, 1, 12),
            Field::Day => self.day = wrap(self.day + by, 1, days_in_month(self.year, self.month)),
            Field::Hour => self.hour = wrap(self.hour + by, 0, 23),
            Field::Minute => self.minute = wrap(self.minute + by, 0, 59),
            Field::Clock => self.clock_24h = !self.clock_24h,
            Field::Offset => {
                let utc = self.secs();
                let old = self.zone.unwrap_or_else(|| Zone::for_offset(self.legacy_offset, utc));
                let zone = if by > 0 { old.east() } else { old.west() };
                let cursor = self.cursor;
                *self = Self::in_zone(utc, Some(zone), self.legacy_offset as i16, self.clock_24h);
                self.cursor = cursor;
            }
        }
        self.day = self.day.min(days_in_month(self.year, self.month));
    }

    pub fn text(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02} {}",
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            format!("{} {}", self.zone_text(), if self.clock_24h { "24" } else { "12" })
        )
    }

    pub fn face(&self) -> UndoFace {
        let w = picker_w();
        let mut rgba = vec![0u8; (w * PICKER_H * 4) as usize];
        for (i, cell) in CELLS.iter().enumerate() {
            let text = self.cell_text(i);
            if text.is_empty() {
                continue;
            }
            let mut buf = vec![0u8; (cell * PICKER_H * 4) as usize];
            if let Some(font) = text::label_font() {
                let layout = text::fit(font, &text, *cell as f32, 1, PICKER_PX, PICKER_MIN_PX);
                text::draw_centred(&mut buf, *cell, PICKER_H, &layout, INK);
            }
            blit(&mut rgba, w, &buf, *cell, PICKER_H, cell_x(i), 0);
        }
        UndoFace {
            rgba,
            w,
            h: PICKER_H,
        }
    }

    fn cell_text(&self, cell: usize) -> String {
        match cell {
            0 => format!("{:04}", self.year),
            1 | 3 => "-".into(),
            2 => format!("{:02}", self.month),
            4 => format!("{:02}", self.day),
            6 if !self.clock_24h => format!("{}{}", if self.hour < 12 { "AM" } else { "PM" }, (self.hour + 11) % 12 + 1),
            6 => format!("{:02}", self.hour),
            7 => ":".into(),
            8 => format!("{:02}", self.minute),
            10 => self.zone_text(),
            12 => (if self.clock_24h { "24 hours" } else { "12 hours" }).into(),
            _ => String::new(),
        }
    }

    fn zone_text(&self) -> String {
        if let Some(zone) = self.zone { return zone.name().to_owned(); }
        if self.legacy_offset == 0 { return "UTC".into(); }
        let sign = if self.legacy_offset < 0 { '-' } else { '+' };
        let mins = self.legacy_offset.abs();
        format!("UTC{sign}{:02}:{:02}", mins / 60, mins % 60)
    }

    pub fn draw(
        &self,
        canvas: Canvas,
        line: Option<TexId>,
        hint: Option<TexId>,
        back: Option<(TexId, u32)>,
        out: &mut Vec<Draw>,
    ) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: OUT_H as f32,
            colour: BACKDROP,
        });
        let w = picker_w() as f32;
        let x = canvas.centred(w);
        let y = (OUT_H as f32 - PICKER_H as f32) / 2.0 - HINT_DROP / 2.0;
        if let Some(tex) = line {
            out.push(Draw::Tex {
                x,
                y,
                w,
                h: PICKER_H as f32,
                tex,
                alpha: 1.0,
            });
        }
        let cell = FIELD_CELL[self.cursor];
        out.push(Draw::Rect {
            x: x + cell_x(cell) as f32,
            y: y + PICKER_H as f32 + CARET_GAP,
            w: CELLS[cell] as f32,
            h: CARET_H,
            colour: [
                INK[0] as f32 / 255.0,
                INK[1] as f32 / 255.0,
                INK[2] as f32 / 255.0,
                1.0,
            ],
        });
        let hint_y = y + PICKER_H as f32 + HINT_DROP;
        let hw = hint_width(SET_CLOCK_KEY, SET_CLOCK_LABEL);
        let (Some(back), Some(tex)) = (back, hint) else {
            if let Some(tex) = hint {
                out.push(Draw::Tex {
                    x: canvas.centred(hw as f32),
                    y: hint_y,
                    w: hw as f32,
                    h: HINT_H as f32,
                    tex,
                    alpha: 1.0,
                });
            }
            return;
        };
        for (tex, w, x) in centred_hints(canvas, &[back, (tex, hw)], LEGEND_GAP) {
            out.push(Draw::Tex {
                x,
                y: hint_y,
                w: w as f32,
                h: HINT_H as f32,
                tex,
                alpha: 1.0,
            });
        }
    }
}

pub fn set_clock_hint_face() -> UndoFace {
    crate::plate::hint_face(SET_CLOCK_KEY, SET_CLOCK_LABEL)
}

fn picker_w() -> u32 {
    CELLS.iter().sum()
}

fn cell_x(cell: usize) -> u32 {
    CELLS[..cell].iter().sum()
}

fn wrap(v: i64, lo: i64, hi: i64) -> i64 {
    (v - lo).rem_euclid(hi - lo + 1) + lo
}
