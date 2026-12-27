//! Fixed function shortcuts and editable game-only key mapping. Menu/power stay fixed.
use slot_input::{Action, Btn, RawEvent};
use slot_store::ButtonLayout;
use std::path::Path;

pub const KEYS: [Btn; 14] = [
    Btn::Up,
    Btn::Down,
    Btn::Left,
    Btn::Right,
    Btn::A,
    Btn::B,
    Btn::X,
    Btn::Y,
    Btn::L1,
    Btn::R1,
    Btn::L2,
    Btn::R2,
    Btn::Start,
    Btn::Select,
];
pub const TARGETS: [Option<Btn>; 11] = [
    None,
    Some(Btn::Up),
    Some(Btn::Down),
    Some(Btn::Left),
    Some(Btn::Right),
    Some(Btn::A),
    Some(Btn::B),
    Some(Btn::L1),
    Some(Btn::R1),
    Some(Btn::Start),
    Some(Btn::Select),
];
pub fn key_name(b: Btn) -> &'static str {
    match b {
        Btn::Up => "Up",
        Btn::Down => "Down",
        Btn::Left => "Left",
        Btn::Right => "Right",
        Btn::A => "A",
        Btn::B => "B",
        Btn::X => "X",
        Btn::Y => "Y",
        Btn::L1 => "L1",
        Btn::R1 => "R1",
        Btn::L2 => "L2",
        Btn::R2 => "R2",
        Btn::Start => "START",
        Btn::Select => "SELECT",
        Btn::Menu => "M",
        _ => "Keep Key",
    }
}
fn key_id(b: Btn) -> &'static str {
    match b {
        Btn::Up => "UP",
        Btn::Down => "DOWN",
        Btn::Left => "LEFT",
        Btn::Right => "RIGHT",
        _ => key_name(b),
    }
}
fn parse_key(s: &str) -> Option<Btn> {
    KEYS.into_iter().find(|b| key_id(*b) == s)
}
pub fn target_name(b: Option<Btn>) -> &'static str {
    match b {
        None => "Unmapped",
        Some(Btn::L1) => "Game L",
        Some(Btn::R1) => "Game R",
        Some(v) => key_name(v),
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Scope {
    Shelf,
    Game,
    Global,
}
impl Scope {
    fn overlaps(self,other:Self)->bool {self==other||self==Self::Global||other==Self::Global}
    pub fn label(self) -> &'static str {
        match self {
            Self::Shelf => "Main Menu",
            Self::Game => "Game",
            Self::Global => "General",
        }
    }

}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Function {
    Previous,
    Next,
    Favorites,
    Recents,
    Letters,
    Favorite,
    Core,
    Save,
    Load,
    Rewind,
    Fast,
    Album,
    Cheats,
    Help,
    ShaderPrev,
    ShaderNext,
    Colour,
    PalettePrev,
    PaletteNext,
    Link,
    BrightnessUp,
    BrightnessDown,
    BlueUp,
    BlueDown,
    Mute,
    GbStretch,
    GbOriginal,
}
impl Function {
    pub const ALL: [Self; 27] = [
        Self::Previous,
        Self::Next,
        Self::Favorites,
        Self::Recents,
        Self::Letters,
        Self::Favorite,
        Self::Core,
        Self::Save,
        Self::Load,
        Self::Rewind,
        Self::Fast,
        Self::Album,
        Self::Cheats,
        Self::Help,
        Self::ShaderPrev,
        Self::ShaderNext,
        Self::Colour,
        Self::PalettePrev,
        Self::PaletteNext,
        Self::Link,
        Self::BrightnessUp,
        Self::BrightnessDown,
        Self::BlueUp,
        Self::BlueDown,
        Self::Mute,
        Self::GbStretch,
        Self::GbOriginal,
    ];
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|f| *f == self).unwrap()
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Previous => "previous",
            Self::Next => "next",
            Self::Favorites => "favorites",
            Self::Recents => "recents",
            Self::Letters => "letters",
            Self::Favorite => "favorite",
            Self::Core => "core",
            Self::Save => "save",
            Self::Load => "load",
            Self::Rewind => "rewind",
            Self::Fast => "fast",
            Self::Album => "album",
            Self::Cheats => "cheats",
            Self::Help => "help",
            Self::ShaderPrev => "shader_prev",
            Self::ShaderNext => "shader_next",
            Self::Colour => "colour",
            Self::PalettePrev => "palette_prev",
            Self::PaletteNext => "palette_next",
            Self::Link => "link",
            Self::BrightnessUp => "brightness_up",
            Self::BrightnessDown => "brightness_down",
            Self::BlueUp => "blue_up",
            Self::BlueDown => "blue_down",
            Self::Mute => "mute",
            Self::GbStretch => "gb_stretch",
            Self::GbOriginal => "gb_original",
        }
    }
    pub fn scope(self) -> Scope {
        match self {
            Self::Previous
            | Self::Next
            | Self::Favorites
            | Self::Recents
            | Self::Letters
            | Self::Favorite
            | Self::Core => Scope::Shelf,
            Self::BrightnessUp
            | Self::BrightnessDown
            | Self::BlueUp
            | Self::BlueDown
            | Self::Mute => Scope::Global,
            _ => Scope::Game,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Previous => "Previous Platform",
            Self::Next => "Next Platform",
            Self::Favorites => "Favorites",
            Self::Recents => "Recents",
            Self::Letters => "Letter Search",
            Self::Favorite => "Favorite Game",
            Self::Core => "Select Core",
            Self::Save => "Save State",
            Self::Load => "Load Latest",
            Self::Rewind => "Rewind",
            Self::Fast => "Fast Forward",
            Self::Album => "Save State Gallery",
            Self::Cheats => "Cheats",
            Self::Help => "Shortcuts",
            Self::ShaderPrev => "Previous Shader",
            Self::ShaderNext => "Next Shader",
            Self::Colour => "Color Correction",
            Self::PalettePrev => "Previous Palette",
            Self::PaletteNext => "Next Palette",
            Self::Link => "Link Menu",
            Self::BrightnessUp => "Increase Brightness",
            Self::BrightnessDown => "Decrease Brightness",
            Self::BlueUp => "Increase Blue Light Filter",
            Self::BlueDown => "Decrease Blue Light Filter",
            Self::Mute => "Mute",
            Self::GbStretch => "GB/GBC Stretched",
            Self::GbOriginal => "GB/GBC Original Aspect",
        }
    }
    pub fn action(self) -> Option<Action> {
        Some(match self {
            Self::Previous => Action::GbaDown(Btn::L1),
            Self::Next => Action::GbaDown(Btn::R1),
            Self::Favorites => Action::GbaDown(Btn::L2),
            Self::Recents => Action::GbaDown(Btn::R2),
            Self::Letters => Action::GbaDown(Btn::X),
            Self::Favorite => Action::GbaDown(Btn::Y),
            Self::Core => Action::GbaDown(Btn::Start),
            Self::Save => Action::SaveState,
            Self::Load => Action::LoadState,
            Self::Album => Action::OpenStates,
            Self::Cheats => Action::OpenCheats,
            Self::Help => Action::OpenHelp,
            Self::ShaderPrev => Action::ShaderPrev,
            Self::ShaderNext => Action::ShaderNext,
            Self::Colour => Action::ColourCorrectionToggle,
            Self::PalettePrev => Action::PalettePrev,
            Self::PaletteNext => Action::PaletteNext,
            Self::Link => Action::GameMenu,
            Self::BrightnessUp => Action::BrightnessUp,
            Self::BrightnessDown => Action::BrightnessDown,
            Self::BlueUp => Action::BlueLightUp,
            Self::BlueDown => Action::BlueLightDown,
            Self::Mute => Action::MuteToggle,
            Self::GbStretch => Action::GbStretch,
            Self::GbOriginal => Action::GbOriginal,
            Self::Fast | Self::Rewind => return None,
        })
    }
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Prefix {
    None,
    Menu,
    Select,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Chord {
    pub prefix: Prefix,
    pub key: Btn,
}
impl Chord {
    pub fn new(prefix: Prefix, key: Btn) -> Self {
        Self { prefix, key }
    }
    pub fn label(self) -> String {
        format!(
            "{}{}",
            match self.prefix {
                Prefix::None => "",
                Prefix::Menu => "M + ",
                Prefix::Select => "SELECT + ",
            },
            key_name(self.key)
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Controls {
    pub shortcuts: bool,
    pub game: bool,
    pub configured: bool,
    pub bindings: [Option<Chord>; 27],
    pub mapping: [Option<Btn>; 14],
}
impl Default for Controls {
    fn default() -> Self {
        use Prefix::*;
        let mut c = Self {
            shortcuts: false,
            game: false,
            configured: false,
            bindings: [Option::None; 27],
            mapping: [Option::None; 14],
        };
        let defs = [
            (Function::Previous, None, Btn::L1),
            (Function::Next, None, Btn::R1),
            (Function::Favorites, None, Btn::L2),
            (Function::Recents, None, Btn::R2),
            (Function::Letters, None, Btn::X),
            (Function::Favorite, None, Btn::Y),
            (Function::Core, None, Btn::Start),
            (Function::Save, Menu, Btn::R1),
            (Function::Load, Menu, Btn::L1),
            (Function::Rewind, Menu, Btn::L2),
            (Function::Fast, Menu, Btn::R2),
            (Function::Album, Menu, Btn::X),
            (Function::Cheats, Menu, Btn::Y),
            (Function::Help, Menu, Btn::Start),
            (Function::ShaderPrev, Menu, Btn::B),
            (Function::ShaderNext, Menu, Btn::A),
            (Function::Colour, Menu, Btn::Left),
            (Function::PalettePrev, Menu, Btn::Up),
            (Function::PaletteNext, Menu, Btn::Down),
            (Function::Link, Menu, Btn::Select),
            (Function::BrightnessUp, Select, Btn::Up),
            (Function::BrightnessDown, Select, Btn::Down),
            (Function::BlueUp, Select, Btn::Right),
            (Function::BlueDown, Select, Btn::Left),
            (Function::Mute, Menu, Btn::Right),
        ];
        for (f, p, k) in defs {
            c.bindings[f.index()] = Some(Chord::new(p, k));
        }
        c.seed(ButtonLayout::Off);
        c.configured = false;
        c
    }
}
impl Controls {
    pub const FILE: &'static str = "Config/input-controls.txt";
    // Function bindings are fixed. Ignore all previous user shortcut definitions.
    pub fn fixed(mut self) -> Self {
        self.shortcuts=self.game;
        self.bindings=Self::default().bindings;
        self
    }
    pub fn seed(&mut self, layout: ButtonLayout) {
        for (i, key) in KEYS.into_iter().enumerate() {
            self.mapping[i] = match (layout, key) {
                (ButtonLayout::Both | ButtonLayout::XyShoulders, Btn::X) => Some(Btn::L1),
                (ButtonLayout::Both | ButtonLayout::XyShoulders, Btn::Y) => Some(Btn::R1),
                (ButtonLayout::Both | ButtonLayout::SwapShoulders, Btn::L2) => Some(Btn::L1),
                (ButtonLayout::Both | ButtonLayout::SwapShoulders, Btn::R2) => Some(Btn::R1),
                (ButtonLayout::Both | ButtonLayout::SwapShoulders, Btn::L1 | Btn::R1) => None,
                (_, Btn::X | Btn::Y | Btn::L2 | Btn::R2) => None,
                _ => Some(key),
            };
        }
        self.configured = true;
    }
    pub fn validate(&self) -> Result<(),String> {
        if self.mapping.iter().any(|key| !TARGETS.contains(key)) {return Err("Invalid target button".into());}
        Ok(())
    }
    pub fn validate_for_layout(&self,layout:ButtonLayout)->Result<(),String> {
        if self.game && layout!=ButtonLayout::Off {return Err("Set the button preset to None".into());}
        self.validate()
    }
    pub fn encode(&self) -> String {
        let mut s=format!("version=1\ngame={}\nconfigured={}\n",self.game as u8,self.configured as u8);
        for (i,key) in KEYS.into_iter().enumerate() {
            s.push_str(&format!("map.{}={}\n",key_id(key),self.mapping[i].map_or("none",key_id)));
        }
        s
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut c = Self::default();
        let mut seen = std::collections::HashSet::new();
        for line in text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let Some((k, v)) = line.split_once('=') else {
                return Err("Invalid config format".into());
            };
            if !seen.insert(k) {
                return Err(format!("Duplicate config key: {k}"));
            }
            match k {
                "version" => {
                    if v != "1" {
                        return Err("Unsupported input config version".into());
                    }
                }
                "game" | "configured" => {
                    let on = match v {
                        "0" => false,
                        "1" => true,
                        _ => return Err("Invalid toggle value".into()),
                    };
                    match k {
                        "game" => c.game = on,
                        _ => c.configured = on,
                    }
                }
                _ => {
                    if let Some(id) = k.strip_prefix("map.") {
                        if let Some(i) = KEYS.iter().position(|b| key_id(*b) == id) {
                            c.mapping[i] = if v == "none" {
                                None
                            } else {
                                Some(parse_key(v).ok_or("Invalid button mapping format")?)
                            };
                        }
                    }
                }
            }
        }
        let c=c.fixed();
        c.validate()?;
        Ok(c)
    }
    pub fn read(root: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(root.join(Self::FILE)) {
            Ok(t) => Self::parse(&t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn write(&self, root: &Path) -> Result<(), String> {
        let fixed=self.clone().fixed();
        fixed.validate()?;
        slot_store::atomic_write(&root.join(Self::FILE), fixed.encode().as_bytes())
            .map_err(|e| format!("Cannot save input config: {e}"))
    }
}

pub enum Route {
    Pass,
    Consume {
        trigger: Option<(Function, bool)>,
        prefix: Prefix,
    },
}
#[derive(Default)]
pub struct Router {
    menu: bool,
    select: bool,
    held: Vec<(Btn, Option<Function>)>,
}
impl Router {
    pub fn feed(&mut self, ev: RawEvent, scope: Option<Scope>, c: &Controls) -> Route {
        let (down, key) = match ev {
            RawEvent::Down(k) => (true, k),
            RawEvent::Up(k) => (false, k),
        };
        if key == Btn::Menu {
            self.menu = down;
        }
        if key == Btn::Select {
            self.select = down;
        }
        if !down {
            if let Some(i) = self.held.iter().position(|(k, _)| *k == key) {
                let (_, f) = self.held.remove(i);
                return Route::Consume {
                    trigger: f.map(|f| (f, false)),
                    prefix: Prefix::None,
                };
            }
            return Route::Pass;
        }
        if self.held.iter().any(|(k, _)| *k == key) {
            return Route::Consume {
                trigger: None,
                prefix: Prefix::None,
            };
        }
        if !c.shortcuts || scope.is_none() || key == Btn::Menu {
            return Route::Pass;
        }
        let prefix = if self.menu {
            Prefix::Menu
        } else if self.select && key != Btn::Select {
            Prefix::Select
        } else {
            Prefix::None
        };
        let f = Function::ALL.into_iter().find(|f| {
            f.scope().overlaps(scope.unwrap())
                && c.bindings[f.index()] == Some(Chord::new(prefix, key))
        });
        if f.is_some()
            || (prefix == Prefix::Menu && KEYS.contains(&key))
            || (scope == Some(Scope::Shelf)
                && matches!(
                    key,
                    Btn::X | Btn::Y | Btn::L1 | Btn::R1 | Btn::L2 | Btn::R2 | Btn::Start
                ))
        {
            self.held.push((key, f));
            Route::Consume {
                trigger: f.map(|f| (f, true)),
                prefix,
            }
        } else {
            Route::Pass
        }
    }
}

#[derive(Default)]
pub struct GameMap {
    held: Vec<(Btn, Option<Btn>)>,
}
impl GameMap {
    pub fn clear(&mut self) {
        self.held.clear();
    }
    pub fn feed(&mut self, a: Action, c: &Controls) -> Option<Action> {
        match a {
            Action::GbaDown(key) => {
                let i = KEYS.iter().position(|b| *b == key)?;
                if self.held.iter().any(|(p, _)| *p == key) {
                    return None;
                }
                let target = c.mapping[i];
                let already = target.is_some() && self.held.iter().any(|(_, t)| *t == target);
                self.held.push((key, target));
                if already {
                    None
                } else {
                    target.map(Action::GbaDown)
                }
            }
            Action::GbaUp(key) => {
                let i = self.held.iter().position(|(p, _)| *p == key)?;
                let (_, target) = self.held.remove(i);
                if self.held.iter().any(|(_, t)| *t == target) {
                    None
                } else {
                    target.map(Action::GbaUp)
                }
            }
            _ => Some(a),
        }
    }
}
