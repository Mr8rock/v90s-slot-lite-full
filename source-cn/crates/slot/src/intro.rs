use crate::audio::{Ring, OUTPUT_HZ};
use crate::resample::Resampler;

use slot_store::Platform;

const FPS: f64 = 60.;

/// The build packs independent 60 fps LZ4 scanout frames followed by 48 kHz stereo PCM.
pub(crate) struct Intro {
    bytes: &'static [u8],
    frames: usize,
    payload: usize,
    elapsed: f64,
    pub(crate) displayed: Option<usize>,
    audio_started: bool,
    pub pixels: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_audio_callback_keeps_every_sample_without_video_updates() {
        for platform in [Platform::Gb, Platform::Gbc, Platform::Gba] {
            let ring = Ring::new(0);
            ring.reopen(OUTPUT_HZ);
            let mut movie = Intro::new(platform);
            movie.advance(0., &ring, 100);
            let mut pcm = movie.bytes[movie.offset(movie.frames)..].chunks_exact(2);
            while ring.intro_active() {
                let mut block = [0; 1024];
                ring.fill(&mut block);
                for sample in block {
                    let expected = pcm.next().map_or(0, |s| i16::from_le_bytes([s[0], s[1]]));
                    assert_eq!(sample, expected);
                }
            }
            assert!(pcm.next().is_none());
        }
    }

    #[test]
    fn platform_movies_play_every_frame_and_sound_through_the_last_tick() {
        for (platform, count) in [(Platform::Gb, 274), (Platform::Gbc, 270), (Platform::Gba, 248)] {
            let ring = Ring::new(0);
            ring.reopen(OUTPUT_HZ);
            let mut movie = Intro::new(platform);
            assert_eq!(movie.frames, count);
            let mut seen = vec![false; count];
            let mut heard = false;
            let mut coloured = false;
            for _ in 0..2 * (count + 10) {
                movie.advance(1. / 60., &ring, 100);
                seen[movie.displayed.unwrap()] = true;
                coloured |= movie.pixels.chunks_exact(4).any(|p| p[0] > 32 || p[1] > 32 || p[2] > 32);
                let mut audio = [0; 1600];
                ring.fill(&mut audio);
                heard |= audio.iter().any(|s| *s != 0);
                if movie.complete(&ring) { break; }
            }
            assert!(movie.complete(&ring) && seen.iter().all(|seen| *seen) && coloured && heard);
            assert!(!ring.intro_active());
            assert_eq!(movie.pixels[3], if platform == Platform::Gba { 255 } else { 0 });
        }
    }
}

impl Intro {
    pub fn new(platform: Platform) -> Self {
        let bytes: &'static [u8] = match platform {
            Platform::Fc | Platform::Sfc => unreachable!("console intro disabled"),
            Platform::Gb => include_bytes!("../assets/intro/GB.clip"),
            Platform::Gbc => include_bytes!("../assets/intro/GBC.clip"),
            Platform::Gba => include_bytes!("../assets/intro/GBA.clip"),
        };
        let frames = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let mut movie = Self {
            bytes,
            frames,
            payload: 4 * (frames + 2),
            elapsed: 0.,
            displayed: None,
            audio_started: false,
            pixels: vec![0; if platform==Platform::Gba {480*320*4} else {240*160*4}],
        };
        movie.decode(0);
        movie
    }
    fn offset(&self, index: usize) -> usize {
        let at = 4 + index * 4;
        self.payload + u32::from_le_bytes(self.bytes[at..at + 4].try_into().unwrap()) as usize
    }
    pub fn complete(&self, ring: &Ring) -> bool {
        let duration = (self.frames as f64 / FPS)
            .max((self.bytes.len() - self.offset(self.frames)) as f64 / (4. * OUTPUT_HZ as f64));
        self.elapsed >= duration && (!ring.intro_active() || self.elapsed >= duration + 0.25)
    }
    fn decode(&mut self, index: usize) {
        if self.displayed != Some(index) {
            let data = &self.bytes[self.offset(index)..self.offset(index + 1)];
            lz4_flex::block::decompress_into(data, &mut self.pixels).expect("built-in intro frame");
            self.displayed = Some(index);
        }
    }

    pub fn advance(&mut self, dt: f32, ring: &Ring, gain: u8) {
        if !self.audio_started {
            let rate = ring.sample_rate();
            if rate > 0 {
                let mut pcm: Vec<i16> = self.bytes[self.offset(self.frames)..].chunks_exact(2)
                    .map(|s| i16::from_le_bytes([s[0], s[1]])).collect();
                if rate != OUTPUT_HZ {
                    let mut converted = Vec::new();
                    pcm.extend_from_slice(&[0; 48]);
                    Resampler::new(OUTPUT_HZ as f64, rate as f64).process(&pcm, &mut converted);
                    pcm = converted;
                }
                ring.start_intro(pcm, gain);
            }
            self.audio_started = true;
        } else {
            ring.intro_volume(gain);
        }
        self.decode(((self.elapsed * FPS) as usize).min(self.frames - 1));
        self.elapsed += f64::from(dt.max(0.));
    }
}
