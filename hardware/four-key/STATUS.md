# Rev B review matrix

Baseline c250a43. **Hold committed routing, fabrication and any performance claims.** This matrix breaks the six Rev A findings into 23 checks in report page order. IDs here are local to this matrix. Closed means the named design or host check succeeded. Bench and layout rows require the evidence listed. [Design files and source specifications](README.md) · [Test procedure](BENCH.md)

| ID | Rev A item | Disposition | Evidence or next acceptance test |
|---|---|---|---|
| 01 | p2 physical connectivity | Closed | [Pin contract](check.py) checked all 173 pins, including 27 explicit opens, against freshly exported XML. [Netlist](four-key.net) includes U5.22/.27 NC and grounded 33. R11 splits the positive strap. |
| 02 | p3 detect marginal AVDD | Closed for design | U6.5 senses U5.32 on VBUS, U6.1 to GP22 and TP24. Threshold range 4.557–4.743 V. Detection latency and short dips remain in 04. |
| 03 | p3 cold restart after brownout | Closed for controlled procedure | [Bench §1](BENCH.md) requires recorded ≤0.7 V before monotonic return, every time. Host protocol latches a detected failure. Automatic restart is out of scope. |
| 04 | p3 transient stress and isolation | Bench gate | Scope differential pin limits and input current during bounce, interruption and shallow dips with DVDD alive. Characterize reference discharge and supervisor blind time. If any limit can be exceeded, add isolation and controlled sequencing before continuing. |
| 05 | p3 boot and reset | Closed for host | [Scanner](../../hall-dev/src/ads8167.rs) waits 10 ms, pulses GP21 low for 1 µs via Bus, waits 4 ms and checks READY. [Tests](../../hall-dev/tests/ads8167.rs) cover reset timing and failed startup. |
| 06 | pp3,9 rail and reference integrity | Bench gate | Compare GP23 modes, inrush, loaded ripple, reference offset, HALF, DECAP and sensor startup over cable and load corners. Capture VBUS at U5 and verify U6 assertion and release. |
| 07 | p4 DBZ land orientation | Closed for placement study | [Overlay](placement.pdf) uses the radial [DBZ lands](Bench.pretty/DBZ0003A.kicad_mod). Nearest nominal copper 0.476 mm. Pin 1 and die location shown in underside view. |
| 08 | p4 actual boss, holes and plate | Layout gate | Confirm lot and drawing, peg line, drill limits, flash, solder, registration, courtyard and z-clearance with a physical section. Margin falls from +0.18 to −0.02 mm in the stress case. Resolve before freezing holes. |
| 09 | pp4–5 gap and polarity | Bench gate | Measure magnet-to-die distance and signed H voltage at both endpoints on every sample. Check bottom load, actual travel and 55A4 marking. |
| 10 | p5 local travel calibration | Bench gate | [Screen](screen.py) creates baseline knots for both polarities. Measure both directions, all masks and at least 1,000 pairs per stop, then verify local 200 µm windows on held-out displacements. |
| 11 | p5 noise, drift and headroom | Bench gate | Confirm unclipped, monotonic readings. Require step > 6σ of stationary differences + neighbor + settling + residual drift. Repeat over supply, temperature and gap, including probes removed. |
| 12 | p6 input dielectric | Closed | [BOM](bom.csv) C5–8 1 nF C0G 5%, R1–4 100 Ω 1%. Schematic and values checked by XML comparison. |
| 13 | p6 source dynamics | Bench gate | Compare first and retained codes to long dwell across every directed transition and slot sweep. Probe ringing. Lift R11 for driver experiments if required. |
| 14 | p6 aliasing | Bench gate | Measure spectra and compare paced oversampling plus pre-decimation filtering. Recheck settling, trigger errors and delay. |
| 15 | p7 header numbering | Closed for design | [Pad check](check_lands.py) verifies the 40 physical positions, row spacing and pitch. Verify mating view, USB overhang and solder keepouts at 21. |
| 16 | p7 bias and logic margins | Bench gate | R5–10 define idle levels. Check RP2350 revision, glitch-free isolation release, E9, loaded voltages, overshoot and skew at both ends. |
| 17 | pp7–8 SPI framing and identity | Closed for host | One 3-byte transaction per command, A5A5 pattern and six register readbacks, two-frame flush, tag rejection and prior-aperture timestamp. See 18 for real edges. |
| 18 | pp7–8 adapter and waveforms | Needs revision before powered use | Implement a Pico Bus adapter with GP22 edge latch, GP17 held low across 24 clocks, READY sampled high before CS falls and completion before release. Prove timing in [Bench §2](BENCH.md) and IDs with isolated physical stimuli. |
| 19 | p8 scheduled pairs | Closed for model | 803 frames, 100 retained per key, 250 µs spacing, 31.25 µs slots, wraparound and first/second checks. Manual select/NOP avoids auto-count ambiguity. |
| 20 | p9 converter package | Closed for study | [RHB lands](Bench.pretty/RHB0032E.kicad_mod) checked for 32 peripheral pads, pad 33, four ground holes and four paste windows. Obtain assembler approval in 21. |
| 21 | p9 routing and assembly | Layout gate | TP1–30 include signal and local ground access. Verify continuity, legend, pin 1, planes, short bypass/strap loops, module keepouts, thermal returns, via fill, stencil, DRC, courtyard and assembled fit. |
| 22 | p9 effective capacitance | Needs revision or qualification | [Candidate curves](README.md) cover C1–15. Verify effective capacitance and startup. Resolve C11's 1210 deviation with low-inductance testing and manufacturer concurrence or a qualified smaller alternative. |
| 23 | p9 dynamic acceptance | Bench gate | Check C/V/B/LSpace and separate RSpace clearance. Replay labeled reversals and holds. Under USB/logging load record mean, p99, maximum gap, skew and missed slots. Measure split and host latency independently. |

## Verification record

KiCad 9.0.2 ERC with all severities returned zero warnings and errors. The 63 components matched the BOM and the 146 connected pins formed 25 named nets. In disposable native copies the checker rejected U5.17 moved to MUX_M, U5.33 to 3V3 and R5.2 to VBUS. The re-exported PDF rendered identically at 1,800 pixels. Package checks covered DBZ, RHB, Pico 2 and DBV pad positions or numbering as defined in the script.

Stable Rust 1.100.1 on x86_64 Linux passed seven tests and the original desktop demo. Test doubles injected failed READY, pattern, register, transfer, tag, power and timing conditions. Synthetic CSV runs through screen.py used 20 stops × 2 directions × 8 masks × 1,000 pairs each. A 400-count step passed an 8-count budget in both polarities. Alternating ±40-count interference produced a 488.24-count budget and failed. These are software controls only.
