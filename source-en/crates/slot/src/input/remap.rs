use slot_input::{Btn, RawEvent};
use slot_store::ButtonLayout;

/// Remember the binding selected on press, so a menu or setting change cannot
/// strand a held shoulder. Multiple physical keys may share a logical button.
#[derive(Default)]
pub struct Remap {
    held: Vec<(Btn, Btn)>,
}
impl Remap {
    pub fn feed(&mut self, event: RawEvent, layout: ButtonLayout) -> Option<RawEvent> {
        let (RawEvent::Down(key) | RawEvent::Up(key)) = event;
        if !matches!(key, Btn::X | Btn::Y | Btn::L1 | Btn::R1 | Btn::L2 | Btn::R2) {
            return Some(event);
        }
        match event {
            RawEvent::Down(physical) => {
                if self.held.iter().any(|(p, _)| *p == physical) { return None; }
                let logical = match (layout, physical) {
                    (ButtonLayout::SwapShoulders | ButtonLayout::Both, Btn::L1) => Btn::L2,
                    (ButtonLayout::SwapShoulders | ButtonLayout::Both, Btn::R1) => Btn::R2,
                    (ButtonLayout::SwapShoulders | ButtonLayout::Both, Btn::L2) => Btn::L1,
                    (ButtonLayout::SwapShoulders | ButtonLayout::Both, Btn::R2) => Btn::R1,
                    (ButtonLayout::XyShoulders | ButtonLayout::Both, Btn::X) => Btn::L1,
                    (ButtonLayout::XyShoulders | ButtonLayout::Both, Btn::Y) => Btn::R1,
                    _ => physical,
                };
                let already = self.held.iter().any(|(_, l)| *l == logical);
                self.held.push((physical, logical));
                (!already).then_some(RawEvent::Down(logical))
            }
            RawEvent::Up(physical) => {
                let i = self.held.iter().position(|(p, _)| *p == physical)?;
                let (_, logical) = self.held.remove(i);
                (!self.held.iter().any(|(_, l)| *l == logical)).then_some(RawEvent::Up(logical))
            }
        }
    }
}
