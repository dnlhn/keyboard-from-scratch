# Four-key Hall front end · Rev A

Open [the schematic](four-key.pdf) or load four-key.kicad_pro in KiCad 9. This is a bench circuit. The symbols represent electrical connections only. Footprints, board layout and mechanical stack remain open.

## Parts and rationale

| Quantity | Part | Function |
|---|---|---|
| 4 | Gateron KS-33DD10B060NW-D276 | Low Profile Magnetic Jade Pro |
| 4 | TI DRV5055A4QDBZR | Bipolar linear Hall sensor, SOT-23, 3.3 V |
| 1 | TI ADS8167IRHBT | 16-bit 500 kSPS SAR, integrated 8:1 mux and 4.096 V reference, VQFN-32 |
| 1 | Raspberry Pi Pico 2 | RP2350, USB-powered bench controller |
| 4 each | 100 Ω 1%, 1 nF X7R, 100 nF X7R | Per-channel isolation, input reservoir and local sensor bypass |
| 5 + 1 | 1 µF and 22 µF X7R | U5 bypass, use 10 V or higher and check effective capacitance under bias |
| 2 | 10 kΩ | Pull CS and reset high during boot |

The [Gateron specification](https://www.gateron.com/u_file/2506/10/file/GATERONLowProfileMagneticJadeProSwitchSPEC-KS-33D-001KS-33DD10B060NW-D276KS-33D.pdf) gives 3.5 ± 0.2 mm travel and north-pole fields of 75 ± 10 G at rest and 680 ± 70 G at full travel. Confirm the sample suffix, drawing, measurement plane and magnet clearance before picking a PCB thickness. The sensor reads the component perpendicular to its package face. Measure both sign and amplitude at the proposed die location.

At 3.3 V the [DRV5055 Rev C](https://www.ti.com/lit/ds/symlink/drv5055.pdf) A4 nominal slope is 7.5 mV/mT. Assuming the specified field reaches the die, expect 1.65 V ± 56 mV at rest and 1.65 V ± 510 mV at bottom, with one consistent sign. This gives about 7,260 counts of span at 62.5 µV/count. The average 0.2 mm change is about 415 counts. Local slope near rest may be much smaller. Start with A4 for headroom and evaluate A3 (15 mV/mT) if small movements are lost in noise and measured endpoints permit doubling gain.

## Bring-up

1. Use USB power on [Pico 2](https://datasheets.raspberrypi.com/pico/pico-2-datasheet.pdf). Verify 4.5–5.5 V at AVDD under load before relying on the internal reference. Measure 3V3 at the sensors and DVDD. Check REFP against 4.096 V with a high-impedance probe. The sensor tracks its supply while the reference is fixed. Record rail ripple alongside idle codes.
2. Follow [ADS8167 Rev D](https://www.ti.com/lit/ds/symlink/ads8167.pdf), tables 4-1 and recommended operating conditions, sections 6 and 8. Use single-ended AIN0–3 with grounded COM. Short each mux output to its corresponding ADC input locally. Keep the exposed pad and REFM on ground. Place C11 at pins 5/6 with a short return to pin 4. Probe J2 with minimal stub length.
3. Start SPI0 at 4 MHz, software CS on GP17. Read back configuration, verify READY timing and associate conversions with inputs using a known stimulus on one channel at a time. CS rising starts conversion. Account for returned data from prior conversions before labeling samples. Use manual selection first, then a four-channel sequence.
4. A 250 µs frame permits 62.5 µs per key. Two conversions per slot require 32 kSPS total. Two 24-clock transfers take 12 µs at 4 MHz, leaving 50.5 µs for conversion waits, switching and software. Confirm with a logic analyzer. Compare first and second readings after worst-case channel steps against a long-dwell reading. The nominal 100 ns RC product excludes source impedance and ADC charge transfer. Adjust dwell or evaluate a buffer if bias persists.
5. Fixture three adjacent 1u keys at 19.05 mm pitch and a stabilized 2u key. Check cap and stabilizer clearance through full travel. Log at least 1,000 samples per position on both strokes in 0.2 mm increments, including endpoints. Record gap, temperature, supply, timestamp, channel, raw code and neighbor state. Sweep neighbors individually and together.
6. Proposed screening gate: monotonic response without clipping, minimum local 0.2 mm code change exceeding six times the largest stationary standard deviation plus worst observed neighbor and settling offsets. Replay traces through the trigger logic and count false and missed edges. Measure frame intervals and report jitter separately. Split transport and USB input latency require later instrumentation.

KiCad 9.0.2 ERC returned zero errors and warnings. All 102 assigned pins matched the intended net map. U5 ALERT and SEQSTS are intentionally open. Passive pin types limit ERC to connectivity checks. No bench results yet. Eight inputs cover this fixture only. Revisit mux topology and power for 29 and 34 keys before scaling.
