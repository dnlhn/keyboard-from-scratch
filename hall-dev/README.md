# Hall development platform — milestone 01
Host simulation and no_std actuation library. Run `cargo test` and `cargo run` with stable Rust. No dependencies. Host verification and the layout audit are recorded in ../PROJECT.md.

Defaults: 1.5 mm initial actuation, 0.2 mm rapid press/release, 0.1 mm rest dead zone. Config values are assumed valid; validate before accepting external settings. Linear calibration is only a placeholder. SOCD is a pure pair resolver, not integrated into USB or scan loop; disabled should be production default. No hardware drivers, VIA, WebHID, PCB CAD or flash persistence yet.

## Four-key acquisition

See the [Rev B circuit](../hardware/four-key/README.md) and [bench procedure](../hardware/four-key/BENCH.md). The no_std ads8167 module checks tagged manual pairs using a board-specific Bus interface. Its integration tests use a host model. A Pico adapter must provide rail qualification, a latched fault input, scheduled SPI and actual edge timestamps. The desktop demo still exercises only synthetic travel.
