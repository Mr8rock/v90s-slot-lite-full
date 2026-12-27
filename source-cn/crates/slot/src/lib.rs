macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub mod app;
mod intro;
pub mod audio;
pub mod baseos;
pub mod bezel;
pub mod boot_time;
pub mod bootlogo;
pub mod build_info;
pub mod cable;
pub mod card_log;
pub mod cart_faces;
pub mod core;
pub mod controls;
pub mod core_picker;
#[cfg(unix)]
pub mod crash;
#[cfg(not(unix))]
pub mod crash {
    pub fn install() {}
}
pub mod drc;
pub mod emu;
pub mod face_builder;
pub mod frames;
pub mod frontend;
pub mod input;
pub mod label_cache;
pub mod latency;
pub mod link_art_builder;
pub mod link_kind;
pub mod link_net;
pub mod link_radio;
pub mod wlan_power;
pub mod link_screen;
pub mod link_start;
mod link_wifi;
mod link_room;
mod rom_id;
pub mod link_state;
pub mod loading_mark;
pub mod panel_turn;
pub mod persist;
mod pegasus;
mod lan_saves;
mod phone_transfer;
#[cfg(windows)]
mod desktop_network;
mod museum_job;
mod museum_grid;
mod museum_wifi;
pub mod save_backup;
pub mod prefetch;
pub mod resample;
pub mod rewind;
pub mod root;
pub mod session;
pub mod shot_loader;
pub mod shot_writer;
pub mod state_writer;
pub mod thumb;
pub mod video_mode;
pub mod wallpaper;

mod label_downloads;
