use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Platform {
    #[default]
    Gba,
    Gb,
    Gbc,
    Fc,
    Sfc,
}

impl Platform {
    pub const ALL: [Platform; 5] = [Platform::Gba, Platform::Gbc, Platform::Gb, Platform::Fc, Platform::Sfc];

    pub fn tv(self)->bool { matches!(self, Self::Fc | Self::Sfc) }
    pub fn name(self) -> &'static str {
        match self {
            Platform::Gba => "Game Boy Advance",
            Platform::Gb => "Game Boy",
            Platform::Gbc => "Game Boy Color", Platform::Fc => "Famicom", Platform::Sfc => "Super Famicom",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Platform::Gba => "GBA",
            Platform::Gb => "GB",
            Platform::Gbc => "GBC", Platform::Fc => "FC", Platform::Sfc => "SFC",
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Platform::Gba => &["gba"],
            Platform::Gb | Platform::Gbc => &["gb", "gbc"], Platform::Fc => &["nes", "fds"], Platform::Sfc => &["sfc","smc"],
        }
    }

    pub fn picture(self) -> (u32, u32) {
        match self {
            Platform::Gba => (240, 160),
            Platform::Gb | Platform::Gbc => (160, 144), Platform::Fc => (256,240), Platform::Sfc => (256,224),
        }
    }

    pub fn accepts(self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                ext.eq_ignore_ascii_case("zip") || self.extensions()
                    .iter()
                    .any(|k| ext.eq_ignore_ascii_case(k))
            })
    }
}
