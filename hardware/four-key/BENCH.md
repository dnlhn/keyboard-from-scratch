# Controlled validation procedure

Record board revision, lot and markings, Pico silicon, firmware hash, power source, cable, instrument model, calibration date, probe capacitance, ambient, switch orientation, gap and raw traces with each run. This is a proposed procedure. No physical run is recorded here.

## 1. Power and faults

1. With power disconnected, verify header orientation, 3V3 versus 3V3_EN, VBUS versus VSYS, pin 1 markings, ground and supply continuity, no shorts and silk-to-pad mapping. Confirm R11 fitted. Use USB only, with no backfeed from VSYS, probes, debug leads, test pads or signal generators.
2. Before applying a dip to a populated circuit, bound turn-off on a current-limited fixture with Hall outputs disconnected at R1–4 and reference decay instrumented. Scope AVDD at U5.32, DVDD and sensor VCC, SENSE/AVDD_OK, RST_N, CS, READY, H and AIN, MUX±, ADC±, REFIO, REFP and REFM in synchronized passes. Capture plug-in, removal, cable bounce, slow ramps and shallow dips around 4.65 and 4.50 V with the Pico still running. Compare to the windows below throughout. Stop on any predicted or observed violation. Require controlled rail switching, input isolation or sequenced discharge and re-test if unsafe. Restore Hall paths only after bounding differential stress. Never force a fast AVDD discharge against charged C10/C11.
3. Require monotonic AVDD rise to 4.5–5.5 V and stable 3.0–3.63 V at U1–4 and DVDD. Confirm the supervisor releases and references settle. U5.3 at 25 °C should be 4.091–4.101 V under TI conditions. Check U5.5/6 within ±250 µV buffer offset under specified conditions, HALF near 2.048 V and DECAP near 2.85 V with high impedance only. Record current, inrush, VBUS cable drop, both rail ripples and REF movement under load. Compare normal Pico operation with GP23 forced PWM. Reject data during settling.
4. Latch a GP22 falling edge across transactions. On any dip, scope excursion or unexplained reset, invalidate the run, release reported keys, stop transfers, idle CS high and SCK low. Disconnect USB. Confirm the **actual** AVDD at U5.32 reaches ≤0.7 V and rails and references have decayed before a fresh monotonic startup. A rebound, GP24, GP22 high or firmware reset cannot authorize restart. A Pico reboot also requires external cold-start confirmation. No autonomous hot-plug operation until a hardware interlock has demonstrated this sequence.

Transient absolute limits from TI, measured at the pins, are distinct from operating limits. AIN, COM, MUX and ADC inputs must stay between GND − 0.3 V and AVDD + 0.3 V. Use REFM − 0.3 V to AVDD + 0.3 V for REFIO and REFP. Keep REFM within ±0.1 V of ground. Check digital lines against −0.3 V to DVDD + 0.3 V and Hall outputs against −0.3 V to VCC + 0.3 V. Avoid clamp conduction. The 100 Ω series resistor alone could demand 13.5 mA for 1.65 V against a hypothetical 0.3 V clamp at zero AVDD. This exceeds U5's ±10 mA absolute pin rating and Hall ±1 mA continuous drive. Model or measure current with a bounded test source first. Verify normal COM within ±0.1 V and single-ended inputs within 0…VREF.

## 2. Boot and verify

See [Pico 2](https://datasheets.raspberrypi.com/pico/pico-2-datasheet.pdf), [RP2350](https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf) §12.3 and erratum E9, and [ADS816x](https://www.ti.com/lit/ds/symlink/ads8167.pdf) §§5–7 and pp71–73.

| J1 | Pico function | U5 or U6 |
|---|---|---|
| 21 | GP16 SPI0 RX | U5.26 MISO |
| 22 | GP17 SIO out | U5.23 CS_N |
| 24 | GP18 SPI0 clock | U5.25 SCK |
| 25 | GP19 SPI0 TX | U5.24 MOSI |
| 26 | GP20 SIO in | U5.28 READY |
| 27 | GP21 SIO out | U5.29 RST_N |
| 29 | GP22 SIO in with falling edge latch | U6.1 AVDD_OK |

Disable conflicting internal pulls. Preload GP17 and GP21 high and GP18/19 low before releasing pad isolation. Check ramps, reset glitches and overshoot at both ends. At 3.3 V require ADC input highs >2.31 V and lows <0.99 V, Pico inputs ≥2 V or ≤0.8 V. Confirm loaded READY and MISO levels and idle behavior, especially A2 silicon. Ignore MISO with CS high.

After qualified stable rails wait ≥10 ms. Drive reset low 1 µs (100 ns minimum), release, check READY high by 4 ms with CS high. Recheck loaded references and sensor stability before using data. R6 cannot issue this pulse. Verify the attached [host protocol](../../hall-dev/src/ads8167.rs) with a logic analyzer before trusting IDs.

- SPI0 mode 0, MSB first, 4 MHz. Hold GP17 low through three 8-bit words. Wait for the final shifter edge, then release. Check READY before starting the next frame with CS high. Measure duty 45–55%, CS fall to first capture ≥15 ns, MOSI setup/hold ≥3/4 ns, last falling clock to CS rise ≥7.5 ns, quiet acquisition/aperture ≥30/20 ns. Check MISO enable ≤15 ns, hold ≥2.5 ns and launch delay ≤19 ns at actual sampling phase. Record inter-byte gaps. CS high ≥200 ns for register operations and ≥30 ns otherwise, and **longer than 1.2 µs** for previous-conversion readout.
- Unlock with hex `08 00 AA`, set `08 10 01`, verify `A5 A5` on NOP. Set `08 10 10`. Read addresses 04, 10, 11, 1C, 24 and 27 with `10 aa 00` then NOP. Expect first bytes 00, 10, 00, 00, 00, 00. Stay in manual mode with internal reference, buffer, single-ended grounded COM, single SDO and parity off. Stop on any mismatch.
- Every 31.25 µs alternate select `08 1D kk` for k = 0,1,2,3 cyclically with NOP `00 00 00`. CS rising samples the prior selection. Discard frames 0 and 1. Frame 2 returns key 0 first, frame 3 key 0 second, frames 4/5 key 1, 6/7 key 2 and 8/9 key 3. Compare first, retain second. Verify the high nibble of byte 3 against the expected ID and timestamp the **previous** CS rise. Verify physical channel identity one input at a time. Plain auto advances every conversion. For any future custom sequence explicitly write two counts per ID, loop and read back all fields.
- Measure 32 kSPS aggregate, 6 µs ideal wire time per slot, nominal high time 25.25 µs before overhead. Four retained apertures span 187.5 µs. Capture mean, p99, max gaps, missed slots, drop counts and channel skew under USB and logging load, compared to 250 µs/key. At 0.8 m/s a key crosses 0.2 mm in 250 µs. Measure split-link delay and physical-to-host USB latency separately.

## 3. Analog and motion

Lift the corresponding isolation resistor before injecting a bounded level at AIN. Sweep all 12 directed transitions including wrap, repeated channels and worst observed voltage differences. Compare first and second against a long-dwell mean at several spacings and with probes removed. Look for oscillation and history-dependent bias at H, AIN and the straps. Record noise spectra and evaluate uniform oversampling with filtering before decimation. Repeat timing and step tests after filtering. Trial a shared driver at R11 if needed.

At 3.3 V and 25 °C assume 7.5 mV/mT and a 62.5 µV ideal code. The vendor's 75 ±10 G and 680 ±70 G at 500 gf would imply 7,260 nominal counts for a perpendicular field at the die. The field plane and curve remain unknown. A quadratic with these endpoints gives only 24 counts over the first 0.2 mm. A 1% rail shift could move rest by 273 counts. Keep A4 until downstream noise and measured headroom justify an A3 trial.

For each switch measure signed voltage and actual gap through both strokes with a displacement reference. Exercise all eight states of the other three keys, intended temperature and supply extremes, static and moving neighbors, stabilized key and probes removed. Record ≥1,000 pairs per stop. Use increments ≤200 µm including endpoints. Include the 200 µm grid from rest and a stop exactly 200 µm before measured bottom. Note actual load, normal bottom and 500 gf results separately.

Run `python3 screen.py capture.csv` on one sample, key and gap at a time with a header as follows.

```csv
sample,key,gap_um,condition,direction,neighbors,position_um,aperture_ns,first,second,settled,avdd_mv,vcc_mv,temp_c
```

Use a fixed rest gap as fixture ID, log the moving gap separately. Use condition `baseline` plus distinct IDs for each repeat, temperature and rail setting, directions `down` and `up`, decimal mask 0–7 ordered by increasing other channel ID. Give the retained aperture time, raw first and second codes and independently measured long-dwell code at the same stop. Keep each stop contiguous and time ordered. Record actual temperature, rails, switch ID and all omitted slots, including aborted runs.

The screen rejects non-monotone means, endpoint ADC codes and insufficient local steps. Inspect analog clipping separately. Minimum measured 200 µm step must exceed 6 × worst standard deviation of consecutive stationary differences plus worst absolute neighbor offset, second-sample settling bias and residual shift including return stroke. Review the first-to-settled offset independently. Validate the baseline monotone knots against held-out displacements and both directions before replacing linear calibration. Replay long holds, rapid reversals and returns against labeled physical edges, counting false and missed events. A passing file covers only its captured conditions.
