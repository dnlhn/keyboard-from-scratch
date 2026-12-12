use hall_dev::{Config, Key};

#[test]
fn held_fixed_key_releases_after_switch_to_rapid() {
    let rapid = Config::default();
    let fixed = Config { rapid: false, ..rapid };
    let mut key = Key::default();
    assert!(key.update(1500, fixed));
    assert!(key.update(1400, fixed));
    assert!(key.update(1400, rapid));
    assert!(!key.update(1200, rapid));
    assert!(key.update(1400, rapid));
}
