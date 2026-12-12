use hall_dev::{Config, Key, KEYS};
fn main() {
    let mut keys = [Key::default(); KEYS];
    for travel in [0, 1000, 1500, 2500, 2300, 2100, 2300, 0] {
        let states = core::array::from_fn::<_, KEYS, _>(|i| keys[i].update(if i == 0 { travel } else { 0 }, Config::default()));
        println!("{travel:4} um: {states:?}");
    }
}
