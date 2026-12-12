# Hall development platform — milestone 01
Host simulation and no_std actuation library. Run `cargo test` and `cargo run` with stable Rust. No dependencies. Host verification and the layout audit are recorded in ../PROJECT.md.

Defaults: 1.5 mm initial actuation, 0.2 mm rapid press/release, 0.1 mm rest dead zone. Config values are assumed valid; validate before accepting external settings. Linear calibration is only a placeholder. SOCD is a pure pair resolver, not integrated into USB or scan loop; disabled should be production default. No hardware drivers, VIA, WebHID, PCB CAD or flash persistence yet.

## Four-key PCB plan (not fabrication files)
- Four KS-33D switches, one DRV5055 per switch; sensitivity and physical orientation TBD by measurements.
- Analog multiplexer and 16-bit SPI ADC >=500 kSPS; exact parts and reference TBD.
- RP2350 development board initially, USB host connection, test points on sensor outputs, mux output and supplies.
- Include adjacent keys at 19.05 mm pitch and a stabilized key in mechanical testing; verify switch drawing and magnet clearance before routing.
- Measure rest/bottom field, saturation, noise, crosstalk, settling, power and scan timing. Capture calibrated travel at known positions. Target 4 kHz per key, not a demonstrated result.
- Next: select exact ADC/mux, verify electrical interfaces and sensor supply, create schematic and footprints, then Embassy drivers and USB HID. VIA protocol and browser config follow.
