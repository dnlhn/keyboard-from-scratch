# Build Split Keyboard

Treat layout/prototype_05_coordinates.csv as the approved nominal key centers and widths. Each half has its own coordinate frame. Use layout/prototype_05.png for orientation. Preserve both files exactly. Consult PROJECT.md before changing geometry or hardware assumptions.

Work from hall-dev, the existing dependency-free Rust crate. Keep the actuation library no_std and the desktop simulation host-runnable. From hall-dev run both `cargo test` and `cargo run` after changes. Record toolchain, observed results and the limits of each test.

Develop against the four-key milestone first. Keep bench measurements, mechanical checks and design targets individually identified. Record the exact component revision, setup and conditions for measurements. A geometry audit or host simulation cannot certify a PCB for fabrication.
