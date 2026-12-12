# Prototype 05 handoff

## Decisions and source evidence

Daniel is designing PCBs and cases for two detached asymmetric halves with straight staggered columns, ANSI-style low-profile caps, independent spacebars and no thumb clusters. Preserve the dedicated Escape and grave/tilde keys. The selected direction is Gateron low-profile Magnetic Jade Pro KS-33D switches, multiplexed analog Hall sensing, dual RP2350 controllers, a wired split link and custom Rust firmware. VIA-compatible remapping and a browser configurator for Hall settings are targets.


The CSV contains 29 distinct centers on the left and 34 on the right. Each half's five main columns have constant x, 19.05 mm between columns and between successive keys within a column, and 6 mm total vertical stagger. Bottom-row centers share y = 85.725 mm. Adjacent nominal widths meet within 0.0001 mm of rounding. LSpace is 2u and RSpace is 2.75u. The PNG visually agrees on the split, stagger, key order and bottom rows. Nominal widths describe key units. Actual cap gaps, stabilizer fit and case clearance require hardware checks.

## Firmware evidence

On x86_64 Linux with stable Rust 1.100.1, the supplied starter passed all three original tests. The four-key demo stimulates only key zero. At 0, 1000, 1500, 2500, 2300, 2100, 2300 and 0 µm it reports released, released, pressed, pressed, released, released, pressed and released. The three idle keys stay released.

One additional public-API test reproduced a held key failing to release after changing from fixed to rapid mode below the initial threshold. The fix preserves the held state and initializes rapid tracking at the first rapid sample. The regression checks release after 200 µm of upward motion and re-press after 200 µm downward.

The library models fixed hysteresis, rapid trigger, linear two-point calibration in either sensor polarity, and optional opposing-key resolution. The demo feeds synthetic travel directly, bypassing calibration and the pair resolver. The 3.5 mm travel limit, 0.1 mm rest zone, 1.5 mm actuation and 0.2 mm rapid deltas are software assumptions. Validate external settings before accepting them. Keep opposing-key resolution disabled by default when integrating it. USB HID, scanning, split transport, persistence, VIA and browser configuration are unimplemented.

## Rev B — controlled four-key evaluation

The [electrical study](hardware/four-key/README.md) and [validation matrix](hardware/four-key/STATUS.md) cover the candidate parts and host-tested scan protocol. The following physical checks remain open.


1. Verify the exact KS-33D drawing, cap/stabilizer interfaces, magnet clearance and sensor orientation on adjacent 19.05 mm positions and a stabilized key. Record actual fit before committing footprints.
2. Evaluate the proposed DRV5055 variant, mux, 16-bit SPI ADC, voltage reference and supplies. The starter suggests at least 500 kSPS. Check signal range, saturation and settling on a four-channel bench setup with an RP2350 development board.
3. Capture timestamped raw codes at rest, bottom and known intermediate travel in both directions. Compare idle noise, neighboring-key crosstalk and post-mux settling. Use those traces to evaluate calibration and trigger stability.
4. Capture per-key sample intervals and jitter against the 4 kHz/key target. Measure wired split transport delay separately when a second controller exists. Once HID works, measure physical input to host report with an independent timing reference. Log distributions and test conditions. Scan rate alone cannot establish input latency.

The component choices and physical, analog and timing performance still require validation. No manufacturing-ready PCB or case is included.

## Provenance

SHA-256 of the supplied artifacts (the original Rust archive is included under source/):

    b70485facf95ed3dce35e4e510a01100365f32837b4bfd1efe260e7636fb4a93  hall-dev.zip
    1abea0e531a459c88cedc291db52366688f37c1bd3d8cf4ed2de283516bc6248  prototype_05.png
    66aeed1d80e7ede38c55353e7255d7381eb7f515a3395351671ed0ad7c22c7b1  prototype_05_coordinates.csv
