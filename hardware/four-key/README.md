# Rev B • four-key Hall bench circuit

**Hold routing and fabrication.** Use this revision for design review, a removable switch fixture and host protocol tests. A controlled USB power cycle is required after a dip. No automatic recovery has been qualified.

[KiCad project](four-key.kicad_pro) · [schematic PDF](four-key.pdf) · [native netlist](four-key.net) · [candidate BOM](bom.csv) · [mechanical overlay](placement.pdf) · [bench procedure](BENCH.md) · [review matrix](STATUS.md)

## Electrical changes

- J1 now covers all 40 Pico 2 header positions. Connect the seven digital grounds. Leave AGND, 3V3_EN, VSYS and all other unused pins open. USB at the top, component side facing the observer, left column 1–20 downward, right 40–21 downward. Confirm USB overhang, module body 21 × 51 mm, header fit, underside pads and mating orientation with a continuity fixture. J1.40 is raw USB and J1.36 is regulated 3V3.
- U6 TPS3808G50DBVR senses VBUS at U5.32 while powered by 3V3. GPIO22 reads its open-drain output with R10 to 3V3. MR high, CT open, C15 local. Falling threshold 4.65 V ±2% gives 4.557–4.743 V. Allow up to 2.5% hysteresis, so target ≥4.87 V stable at U5 for release. Some valid USB supplies will inhibit the bench. Release delay is 12–28 ms. Falling response is **20 µs typical** under specified overdrive, with short-pulse rejection. GP22 is a diagnostic, never proof of a clean supply. Treat the whole capture as suspect on a scope excursion or latched fault. See [TI TPS3808 Rev N](https://www.ti.com/lit/ds/symlink/tps3808.pdf) §§4–6, 8.
- R5/R6 bias CS and reset high. R7/R8 hold SCK and MOSI low. R9 biases idle MISO high. R10 provides the fault monitor pull-up. Each asserted 10 kΩ load adds 0.33 mA at 3.3 V. At zero field four Hall sensors draw up to 16 mA combined at 3.3 V. U5 analog current is up to 5 mA at the specified throughput. Include Pico, DVDD switching, active outputs and capacitor inrush in the measured USB budget.
- R1–4 stay 100 Ω ±1% between each H and AIN. Short H traces protect the sensor from capacitive loading. C5–8 are 1 nF C0G ±5% next to U5. The 100 ns product gives a 1.59 MHz pole. It provides little attenuation at the retained stream's 2 kHz Nyquist limit. Source impedance, mux and sampling charge, probing and layout affect settling. Keep U5.19–20 directly connected. U5.18–17 uses R11 fitted at 0 Ω. Reserve local room to lift it and try a stable buffer if required.
- TP1–9 replace J2 in the same order. TP10–13 expose filtered AIN0–3, TP14–17 DECAP, REFIO, REFP and HALF, TP18–23 CS, SCK, MOSI, MISO, READY and reset, TP24 AVDD_OK and TP25 ADC_P. Distribute TP9 and TP26–30 as close ground returns. Put TP5/6 on the straps. Sense only, minimize exposed stubs, verify labels against copper. Use low-capacitance probes and compare unprobed codes.

## Land patterns and stack

U5 uses the [ADS8167 Rev D](https://www.ti.com/lit/ds/symlink/ads8167.pdf) RHB0032E example on pp83–85. Pin 1 is upper left, pin 8 lower left. The 5 mm square package uses 0.50 mm pitch, 0.60 × 0.25 lands on 4.80 row centers. Solder 3.45 mm square pad 33 to ground. Connect 1, 4, 21 and 31 directly to it. Four 0.20 mm drilled ground pads share number 33 per §8.3.1.2. Four 1.49 mm square paste windows give roughly 75% coverage for the example 0.125 mm stencil. Require assembler approval of filled and capped holes, annular ring, mask and paste before layout release. Maintain a continuous plane. Keep converter analog, reference and local bypass connections on one layer away from clocks. No vias between bypasses and pins.

The [Gateron M001 drawing](https://www.gateron.com/u_file/2506/10/file/GATERONLowProfileMagneticJadeProSwitchSPEC-KS-33D-001KS-33DD10B060NW-D276KS-33D.pdf) and [DRV5055 Rev C](https://www.ti.com/lit/ds/symlink/drv5055.pdf) DBZ0003A define the study. Confirm current KS-33DD10B060NW-D276 lot and drawing before making any drill template. Check two Ø1.70 ±0.05 peg holes on 10.15 spacing, central Ø5.20 opening and Hall axis 4.30 ±0.05 perpendicular to the peg line. Treat the switch as mechanical only. Use C, V, B and LSpace from the [approved centers](../../layout/prototype_05_coordinates.csv). Confirm 1.20 mm plate separately from the illustrated 1.20 mm PCB. Check key skirts, wire, stabilizer, steel and pegs through travel. Validate RSpace separately.

Place DBZ on the underside with its long body axis radial. Mirror the library once on board flip. Inspect 55A4 and pin 1. The plane of the die lies 0.65 ±0.08 above the seating plane with ±0.05 in-plane uncertainty. Measure solder height and magnet-to-die gap. North approaching from the package bottom should increase OUT. Verify sign. The three orientations give rectangular copper margins 0, 0.080 and **0.476 mm** respectively for pin 3 inward, pair inward and radial. Radial margin = hypot(4.30 − 0.95 − 0.30, 1.05 − 0.65) − 2.60. Max mold clearance is only 0.18 mm nominal and −0.02 mm with 4.25 offset and Ø5.50 stress opening. The candidate courtyard overlaps the nominal hole by 0.30 mm. Establish a positive worst-case 3D margin including flash, tolerances, drill registration, mask and placement before resolving this conflict.

## Capacitor qualification

Values in [the BOM](bom.csv) are evaluation candidates. TDK curves are typical. Obtain current production limits and verify assembled parts over DC bias, temperature, tolerance and aging.

| Location | Curve and disposition |
|---|---|
| U1–4 pins 1/3, U6.6 | [100 nF X7R](https://product.tdk.com/info/en/documents/chara_sheet/C1608X7R1H104K080AA.pdf) local. Check ≥10 nF effective at Hall pins and U6 rail stability. |
| AIN0–3 | [1 nF C0G](https://product.tdk.com/info/en/documents/chara_sheet/C1608C0G1H102J080AA.pdf) at C5–8. Confirm ringing, settling and aliasing. |
| C9, C10, C13, C14 | [2.2 µF 25 V X7R](https://product.tdk.com/info/en/documents/chara_sheet/C2012X7R1E225K125AE.pdf) to target ≥1 µF effective. At 5.5 V the plot suggests <10% loss. With 10% bias allowance, 10% tolerance and 15% thermal allowance, the illustrative remaining value is 1.51 µF before aging. Verify startup with larger C9, including READY and unloaded DECAP. C10 returns directly to REFM. |
| C11 | [22 µF 16 V X7R](https://product.tdk.com/info/en/documents/chara_sheet/c3225x7r1c226m250ac.pdf) shows about 5% loss at 4.096 V before tolerance. **Open deviation** — 1210 favors bias retention but exceeds TI's 0603/0805 guidance for low ESL. Qualify effective C, 0–1.3 Ω series resistance, loop inductance, transient stability and noise at pins 5/6 to 4. Obtain TI concurrence or revise before release. |
| C12 | [1 µF 16 V X7R](https://product.tdk.com/info/en/documents/chara_sheet/C2012X7R1C105K125AA.pdf) at U5.7. Verify HALF near 2.048 V unloaded. |

A possible 0805 alternative for C11 is [Cal-Chip GMC21X7R226M10NT](https://www.digikey.com/en/products/detail/cal-chip-electronics-inc/GMC21X7R226M10NT/22461386). Its listing confirms the nominal 22 µF, 10 V X7R rating. Obtain its part-specific bias curve before changing the land and BOM.

## Reproduce

Use KiCad 9 with stock footprints and the local Bench tables. From this folder run the following. The land check uses KiCad's Python bindings and accepts KICAD9_FOOTPRINT_DIR.

```sh
kicad-cli sch erc --severity-all --exit-code-violations -o /tmp/four-key.erc four-key.kicad_sch
python3 check.py
/usr/bin/python3 check_lands.py
kicad-cli sch export netlist --format kicadsexpr -o /tmp/four-key.net four-key.kicad_sch
kicad-cli sch export pdf -o /tmp/four-key.pdf four-key.kicad_sch
cd ../../hall-dev
cargo test
cargo run
```

The committed netlist uses relative source paths. Export dates and absolute tool paths can differ. Tests exercise physical pin assignments, component values, footprint identities, pad geometry and a simulated SPI protocol. The board adapter, measured power recovery, physical fit, calibrated sensing and layout sign-off remain open.
