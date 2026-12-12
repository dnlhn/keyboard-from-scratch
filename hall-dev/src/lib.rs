#![no_std]
pub mod ads8167;

pub const KEYS: usize = 4;
pub const TRAVEL_UM: u16 = 3500;
pub const SCAN_HZ: u32 = 4000;
#[derive(Clone, Copy, Debug)]
pub struct Config { pub actuation: u16, pub press_delta: u16, pub release_delta: u16, pub rapid: bool }
impl Default for Config { fn default() -> Self { Self { actuation: 1500, press_delta: 200, release_delta: 200, rapid: true } } }
#[derive(Clone, Copy, Debug, Default)]
pub struct Key { pub pressed: bool, armed: bool, extreme: u16 }
impl Key {
    pub fn update(&mut self, travel: u16, c: Config) -> bool {
        let x = travel.min(TRAVEL_UM);
        if x <= 100 { *self = Self::default(); return false; }
        if !c.rapid {
            self.pressed = if self.pressed { x > c.actuation.saturating_sub(c.release_delta.max(1)) } else { x >= c.actuation };
            self.armed = false; return self.pressed;
        }
        if !self.armed {
            if self.pressed || x >= c.actuation { self.armed = true; self.pressed = true; self.extreme = x; }
        } else if self.pressed {
            self.extreme = self.extreme.max(x);
            if self.extreme - x >= c.release_delta.max(1) { self.pressed = false; self.extreme = x; }
        } else {
            self.extreme = self.extreme.min(x);
            if x - self.extreme >= c.press_delta.max(1) { self.pressed = true; self.extreme = x; }
        }
        self.pressed
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Calibration { pub rest: u16, pub bottom: u16 }
impl Calibration {
    // Linear approximation only; replace with measured travel lookup table.
    pub fn travel(self, raw: u16) -> Option<u16> {
        let span = self.bottom as i32 - self.rest as i32;
        if span.abs() < 100 { return None; }
        Some((((raw as i32 - self.rest as i32) * TRAVEL_UM as i32 / span).clamp(0, TRAVEL_UM as i32)) as u16)
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Socd { Disabled, Neutral, LastInput, Deepest }
// Order is the timestamp/order of physical press transitions; ties cancel.
pub fn resolve(a: bool, b: bool, da: u16, db: u16, ta: u64, tb: u64, mode: Socd) -> (bool,bool) {
    if !(a && b) { return (a,b); }
    match mode { Socd::Disabled => (a,b), Socd::Neutral => (false,false), Socd::LastInput => (ta>tb,tb>ta), Socd::Deepest => (da>db,db>da) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rapid_cycle() { let mut k=Key::default(); let c=Config::default(); for (x,want) in [(0,false),(1499,false),(1500,true),(2500,true),(2301,true),(2300,false),(2100,false),(2300,true),(0,false),(500,false)] { assert_eq!(k.update(x,c),want); } }
    #[test] fn calibration() { assert_eq!(Calibration{rest:1000,bottom:2000}.travel(1500),Some(1750)); assert_eq!(Calibration{rest:2000,bottom:1000}.travel(1500),Some(1750)); assert_eq!(Calibration{rest:1000,bottom:1000}.travel(1000),None); }
    #[test] fn socd() { assert_eq!(resolve(true,true,2000,1000,1,2,Socd::LastInput),(false,true)); assert_eq!(resolve(true,true,2000,1000,1,2,Socd::Deepest),(true,false)); assert_eq!(resolve(true,true,0,0,1,1,Socd::Neutral),(false,false)); }
}
