use super::*;
use crate::controls::{Controls, Function, KEYS, Scope, TARGETS, key_name, target_name};

impl App {
    pub fn controls(&self)->&Controls {&self.controls}
    pub fn control_context(&self)->Option<Scope> {
        if self.shelf_navigation() {Some(Scope::Shelf)}
        else if matches!(self.phase,Phase::Playing{..}) && self.utility.is_none() && self.in_game_menu.is_none()
            && self.power_menu.is_none() && self.game_menu.is_none() && !self.shutting_down() {Some(Scope::Game)}
        else {None}
    }
    pub fn save_controls(&mut self,value:Controls)->bool {
        let value=value.fixed();
        if let Err(e)=value.validate_for_layout(self.state.button_layout) {self.controls_notice=Some(e);return false;}
        if let Some(root)=self.root() {
            if let Err(e)=value.write(root) {
                eprintln!("slot: game input config: {e}");self.controls_notice=Some("Cannot save settings; check memory card".into());
                self.hud.toast(Toast::CardUnwritable,self.now());return false;
            }
        }
        self.controls=value;self.controls_notice=Some("Saved".into());true
    }
    fn controls_rows(&self,kind:u8)->Vec<String> {
        match kind {
            4=>vec![
                format!("Button Preset: {}",if self.state.button_layout==slot_store::ButtonLayout::Off {"None"} else {self.quick_value(QuickRow::ButtonLayout).unwrap().text()}),
                format!("Per-game custom buttons: {}",if self.controls.game {"On"} else {"Off"}),
                "Current Button Guide".into(),"Reset default game buttons".into()],
            6=>std::iter::once("* Shortcuts when per-game custom buttons are enabled".into())
                .chain(std::iter::once(format!("Custom buttons enabled: {}",if self.controls.game {"On"} else {"Off"})))
                .chain(KEYS.into_iter().enumerate().map(|(i,k)|format!("{} → {}",key_name(k),target_name(self.controls.mapping[i]))))
                .chain(std::iter::once("Restore default mapping and disable".into())).collect(),
            8=>TARGETS.into_iter().map(|t|target_name(t).to_string()).collect(),
            10=>Self::custom_shortcut_help(),
            12=>vec!["Set the button preset to None".into()],
            _=>self.current_control_help(),
        }
    }
    fn custom_shortcut_help()->Vec<String> {
        ["The following changes apply only when per-game custom buttons are enabled",
        "Chords use physical buttons and ignore game mappings",
        "M chords: hold M, then press the corresponding button",
        "SELECT + R1 / L1 → M + R1 / L1: Save / Load",
        "L2 / R2 alone → M + L2 / R2: Rewind / Fast Forward",
        "Rewind / Fast Forward while held; release shoulder to stop",
        "M + X: Save States; M + Y: Cheats",
        "M + START: Shortcuts",
        "SELECT + A / B → M + A / B: Next / Previous shader",
        "SELECT + Y → M + Left: Toggle color correction",
        "Extra color correction unavailable with GBA reflective screen",
        "SELECT + L2 / R2 → M + Up / Down: GB palette",
        "Enable GB palettes in Settings first; not for GBC/GBA",
        "SELECT + M → M + SELECT: Link menu",
        "M + Right: Mute toggle; volume keys still adjust volume",
        "SELECT + Up / Down adjusts brightness; Left / Right blue light unchanged",
        "Tap M for menu; hold M to return home (unchanged)",
        "Menu still uses physical D-pad, A Confirm, B Back",
        "L2/R2 available for game mapping; X/Y no longer auto-turbo",
        "Enable Rewind in Game Settings first; Link requires game support",
        "GB/GBC stretch shortcut removed",
        "Disabling custom buttons restores standard shortcuts; edited mappings kept"]
        .into_iter().map(str::to_string).collect()
    }
    pub(super) fn current_control_help(&self)->Vec<String> {
        if !self.controls.game {return slot_ui::navigation::HELP.iter().map(|s|s.to_string()).collect();}
        let mut rows=vec!["Custom buttons enabled; button preset is None".into(),
            "Fixed: tap M for menu, hold M to exit game".into(),"Menu fixed: D-pad Select, A Confirm, B Back".into(),
            "These functions use fixed chords and cannot be remapped".into()];
        for f in Function::ALL {
            if let Some(chord)=self.controls.bindings[f.index()] {rows.push(format!("{}·{}：{}",f.scope().label(),f.label(),chord.label()));}
        }
        rows.push("Enable Rewind in Game Settings first; turbo disabled".into());
        for (i,k) in KEYS.into_iter().enumerate() {rows.push(format!("{} → {}",key_name(k),target_name(self.controls.mapping[i])));}
        rows
    }
    pub fn utility_footer(&self)->Option<String> {
        let(kind,index)=self.utility?;if kind>=13 {return self.save_notice.clone();}if kind<4 {return None;}
        Some(self.controls_notice.clone().unwrap_or_else(|| match kind {
            4 if index==0=>"L/R Switch preset   A Next level   B Back",
            6 if index==0=>"A View shortcut changes  B Back",
            6=>"Up/Down Select  L/R Adjust  A Choose  B Back",
            8=>"Up/Down Select  L/R Page  A Confirm  B Cancel",
            9|10=>"Up/Down Select  L/R Page  B Back",
            12=>"A Confirm  B Back",
            _=>"Up/Down Select  A Enter / Confirm  B Back",
        }.into()))
    }
    pub(super) fn controls_text(&self,kind:u8,index:usize)->(String,Vec<String>,usize) {
        let title=match kind {4=>"Buttons & Shortcuts".into(),6=>"Per-Game Custom Buttons".into(),
            8=>format!("Physical {} maps to",key_name(KEYS[self.control_target.unwrap_or(0)])),10=>"* Shortcuts when per-game custom buttons are enabled".into(),12=>"Notice".into(),_=>"Current Button Guide".into()};
        (title,self.controls_rows(kind),index)
    }
    fn preset_blocks_mapping(&mut self)->bool {
        if self.state.button_layout==slot_store::ButtonLayout::Off {return false;}
        self.controls_notice=None;self.utility=Some((12,0));true
    }
    fn change_control_value(&mut self,index:usize,right:bool) {
        let Some(index)=index.checked_sub(1) else {return;};
        if self.preset_blocks_mapping(){return;}
        let mut to=self.controls.clone();
        if index==0 {
            to.game=!to.game;
            if to.game&&!to.configured {to.seed(slot_store::ButtonLayout::Off);}
        } else if index<=KEYS.len() {
            let old=TARGETS.iter().position(|v|*v==to.mapping[index-1]).unwrap_or(0);
            to.mapping[index-1]=TARGETS[(old+if right {1}else{TARGETS.len()-1})%TARGETS.len()];to.configured=true;
        } else {return;}
        self.save_controls(to);
    }
    fn change_preset(&mut self,right:bool) {
        let mut paused=false;
        if self.controls.game {
            let mut to=self.controls.clone();to.game=false;
            if !self.save_controls(to){return;}paused=true;
        }
        self.change_setting(QuickRow::ButtonLayout,right);
        self.controls_notice=Some(if paused {"Button preset enabled; custom buttons disabled"}else{"Saved; L/R switch button presets"}.into());
    }
    pub(super) fn controls_input(&mut self,kind:u8,index:usize,action:Action) {
        if action==Action::Eject && matches!(self.phase,Phase::Playing{..}) {self.utility=None;self.eject();return;}
        if kind==12 && matches!(action,Action::GbaDown(Btn::A|Btn::B)|Action::QuickMenu) {
            self.utility=Some((4,1));self.controls_notice=None;return;
        }
        if matches!(action,Action::GbaDown(Btn::B)|Action::QuickMenu) {
            self.controls_notice=None;
            self.utility=match kind {
                4=>{if matches!(self.phase,Phase::Playing{..}) {self.tap_in_game_menu(Some(QuickRow::PlayControls));}None},
                6=>Some((4,1)),8=>Some((6,self.control_target.unwrap_or(0)+2)),10=>Some((6,0)),_=>Some((4,2))};return;
        }
        let count=self.controls_rows(kind).len().max(1);
        let next=match action {
            Action::GbaDown(Btn::Up)=>{self.controls_notice=None;(index+count-1)%count},
            Action::GbaDown(Btn::Down)=>{self.controls_notice=None;(index+1)%count},
            Action::GbaDown(Btn::Left|Btn::Right) if kind==4&&index==0=>{self.change_preset(action==Action::GbaDown(Btn::Right));return;},
            Action::GbaDown(Btn::Left|Btn::Right) if kind==6=>{self.controls_notice=None;self.change_control_value(index,action==Action::GbaDown(Btn::Right));return;},
            Action::GbaDown(Btn::Left)=>index.saturating_sub(6),
            Action::GbaDown(Btn::Right)=>(index+6).min(count-1),
            Action::GbaDown(Btn::A)=>{
                self.controls_notice=None;
                match kind {
                    4=>match index {
                        0=>self.change_preset(true),
                        1=>{if !self.preset_blocks_mapping(){self.utility=Some((6,0));}},
                        2=>self.utility=Some((9,0)),
                        _=>{self.save_controls(Controls::default());},
                    },
                    6 if index==0=>self.utility=Some((10,0)),
                    6 if index==1=>self.change_control_value(index,true),
                    6 if index<=KEYS.len()+1=>{if self.preset_blocks_mapping(){return;}
                        self.control_target=Some(index-2);let i=TARGETS.iter().position(|v|*v==self.controls.mapping[index-2]).unwrap_or(0);self.utility=Some((8,i));},
                    6=>{let mut to=self.controls.clone();to.mapping=Controls::default().mapping;to.configured=false;to.game=false;self.save_controls(to);},
                    8=>{if self.preset_blocks_mapping(){return;}
                        let i=self.control_target.unwrap_or(0);let mut to=self.controls.clone();to.mapping[i]=TARGETS[index];to.configured=true;
                        if self.save_controls(to){self.utility=Some((6,i+2));}},
                    _=>{},
                };return;
            },_=>return,
        };
        self.utility=Some((kind,next));
    }
}
