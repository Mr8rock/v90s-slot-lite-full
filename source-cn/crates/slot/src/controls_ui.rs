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
                eprintln!("slot: game input config: {e}");self.controls_notice=Some("无法保存配置，请检查存储卡".into());
                self.hud.toast(Toast::CardUnwritable,self.now());return false;
            }
        }
        self.controls=value;self.controls_notice=Some("已保存".into());true
    }
    fn controls_rows(&self,kind:u8)->Vec<String> {
        match kind {
            4=>vec![
                format!("按键预设：{}",if self.state.button_layout==slot_store::ButtonLayout::Off {"无"} else {self.quick_value(QuickRow::ButtonLayout).unwrap().text()}),
                format!("游戏内自定义按键：{}",if self.controls.game {"开启"} else {"关闭"}),
                "当前按键说明".into(),"恢复默认游戏按键".into()],
            6=>std::iter::once("※开启游戏自定义按键后快捷键说明".into())
                .chain(std::iter::once(format!("启用自定义按键：{}",if self.controls.game {"开启"} else {"关闭"})))
                .chain(KEYS.into_iter().enumerate().map(|(i,k)|format!("实体 {} → {}",key_name(k),target_name(self.controls.mapping[i]))))
                .chain(std::iter::once("恢复默认映射并关闭".into())).collect(),
            8=>TARGETS.into_iter().map(|t|target_name(t).to_string()).collect(),
            10=>Self::custom_shortcut_help(),
            12=>vec!["请将按键预设设置为无".into()],
            _=>self.current_control_help(),
        }
    }
    fn custom_shortcut_help()->Vec<String> {
        ["以下变化仅在开启游戏内自定义按键后生效",
        "组合键使用实体按键，不随游戏映射改变",
        "M 组合：先按住 M，再按对应实体按键",
        "SELECT + R1 / L1 → M + R1 / L1：存档 / 读档",
        "单独 L2 / R2 → M + L2 / R2：倒带 / 快进",
        "倒带 / 快进按住生效，松开对应肩键结束",
        "M + X：即时存档相册；M + Y：金手指",
        "M + START：快捷键一览",
        "SELECT + A / B → M + A / B：下一 / 上一着色器",
        "SELECT + Y → M + 左：开关色彩校正",
        "GBA 反射屏期间不允许开启额外色彩校正",
        "SELECT + L2 / R2 → M + 上 / 下：GB 调色板",
        "GB 调色板需先在设置中开启，GBC/GBA 不适用",
        "SELECT + M → M + SELECT：联机菜单",
        "M + 右：切换静音；音量键仍调整音量",
        "SELECT + 上 / 下调亮度，左 / 右调蓝光不变",
        "单击 M 打开菜单，长按 M 返回主页不变",
        "菜单仍用实体方向键、A 确认、B 返回",
        "L2/R2 可用于游戏映射，X/Y 不再自动连发",
        "倒带须先在游戏设置中开启；联机功能需游戏支持",
        "GB/GBC 的拉伸与原始比例快捷键已移除",
        "关闭自定义后恢复普通快捷键，保留已编辑映射"]
        .into_iter().map(str::to_string).collect()
    }
    pub(super) fn current_control_help(&self)->Vec<String> {
        if !self.controls.game {return slot_ui::navigation::HELP.iter().map(|s|s.to_string()).collect();}
        let mut rows=vec!["游戏内自定义按键已开启，按键预设为无".into(),
            "固定：单击 M 菜单，长按 M 退出游戏".into(),"菜单固定：方向键选择、A 确认、B 返回".into(),
            "功能操作使用下列固定组合键，不提供自定义".into()];
        for f in Function::ALL {
            if let Some(chord)=self.controls.bindings[f.index()] {rows.push(format!("{}·{}：{}",f.scope().label(),f.label(),chord.label()));}
        }
        rows.push("倒带需先在游戏设置中开启；连发已关闭".into());
        for (i,k) in KEYS.into_iter().enumerate() {rows.push(format!("实体 {} → {}",key_name(k),target_name(self.controls.mapping[i])));}
        rows
    }
    pub fn utility_footer(&self)->Option<String> {
        let(kind,index)=self.utility?;if kind>=13 {return self.save_notice.clone();}if kind<4 {return None;}
        Some(self.controls_notice.clone().unwrap_or_else(|| match kind {
            4 if index==0=>"左右切换按键预设  A 下一档  B 返回",
            6 if index==0=>"A 查看快捷键变化说明  B 返回",
            6=>"上下选择  左右调整  A 选择  B 返回",
            8=>"上下选择  左右翻页  A 确认  B 取消",
            9|10=>"上下选择  左右翻页  B 返回",
            12=>"A 确认  B 返回",
            _=>"上下选择  A 进入 / 确认  B 返回",
        }.into()))
    }
    pub(super) fn controls_text(&self,kind:u8,index:usize)->(String,Vec<String>,usize) {
        let title=match kind {4=>"按键与快捷键".into(),6=>"游戏内自定义按键".into(),
            8=>format!("实体 {} 映射为",key_name(KEYS[self.control_target.unwrap_or(0)])),10=>"※开启游戏自定义按键后快捷键说明".into(),12=>"提示".into(),_=>"当前按键说明".into()};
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
        self.controls_notice=Some(if paused {"按键预设已启用，自定义按键已关闭"}else{"已保存；左右切换按键预设"}.into());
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
