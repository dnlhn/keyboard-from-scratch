use hall_dev::ads8167::{Bus, Fault, Reply, Scanner, SLOT_NS};

#[derive(Default)]
struct Model {
    time: u64,
    reset: bool,
    selected: u8,
    pending: [u8; 3],
    format: u8,
    fail: Option<Fault>,
    bad_power: bool,
}

impl Bus for Model {
    fn power_good(&self) -> bool {
        !self.bad_power
    }
    fn delay_us(&mut self, us: u32) {
        self.time += u64::from(us) * 1000;
    }
    fn now_ns(&self) -> u64 {
        self.time
    }
    fn ready(&self) -> bool {
        self.fail != Some(Fault::Ready)
    }
    fn reset_low(&mut self, asserted: bool) {
        assert_eq!(self.time, if asserted { 10_000_000 } else { 10_001_000 });
        self.reset = asserted;
    }
    fn transfer(&mut self, tx: [u8; 3], start: u64) -> Result<Reply, Fault> {
        assert!(!self.reset && start >= 14_001_000 && start >= self.time);
        if !self.ready() {
            return Err(Fault::Ready);
        }
        let mut bytes = self.pending;
        // Sample before applying the new command, independently of slot index.
        self.pending = [0x12, self.selected, self.selected << 4];
        match tx {
            [0x08, 0, 0xaa] | [0, 0, 0] => (),
            [0x08, 0x10, v] => {
                self.format = v;
                if v == 1 && self.fail != Some(Fault::TestPattern) {
                    self.pending = [0xa5, 0xa5, 0];
                }
            }
            [0x10, reg, 0] => {
                let value = if reg == 0x10 { self.format } else { 0 };
                self.pending[0] = value ^ u8::from(self.fail == Some(Fault::Register(reg)));
            }
            [0x08, 0x1d, next] => self.selected = next,
            _ => panic!("unexpected command {tx:?}"),
        }
        if self.fail == Some(Fault::Channel) {
            bytes[2] ^= 0x10;
        }
        if self.fail == Some(Fault::Power) && tx[1] == 0x1d {
            self.bad_power = true;
        }
        if self.fail == Some(Fault::Transfer) && tx[1] == 0x1d {
            return Err(Fault::Transfer);
        }
        self.time = start
            + if self.fail == Some(Fault::Timing) {
                SLOT_NS
            } else {
                6100
            };
        Ok(Reply {
            bytes,
            cs_fall_ns: start,
            cs_rise_ns: self.time,
        })
    }
}

#[test]
fn manual_pipeline_wraps_and_timestamps_previous_aperture() {
    let mut scan = Scanner::cold_start(Model::default()).unwrap();
    let mut counts = [0; 4];
    let mut previous = [None; 4];
    for frame in 0..803 {
        let result = scan.step().unwrap();
        if frame < 2 {
            assert!(result.is_none());
            continue;
        }
        let r = result.unwrap();
        assert_eq!(r.key, ((frame - 2) / 2) % 4);
        assert_eq!(r.code, 0x1200 + r.key as u16);
        assert_eq!(r.retain, frame % 2 == 1);
        assert_eq!(
            r.aperture_ns,
            14_001_000 + (17 + frame as u64 - 1) * SLOT_NS + 6100
        );
        if r.retain {
            if let Some(t) = previous[r.key].replace(r.aperture_ns) {
                assert_eq!(r.aperture_ns - t, 250_000);
            }
            counts[r.key] += 1;
        }
    }
    assert_eq!(counts, [100; 4]);
}

#[test]
fn bad_startup_and_missed_slots_fail_closed() {
    for fault in [
        Fault::Ready,
        Fault::TestPattern,
        Fault::Register(0x10),
        Fault::Timing,
    ] {
        let bus = Model {
            fail: Some(fault),
            ..Model::default()
        };
        let error = Scanner::cold_start(bus).err().unwrap();
        assert_eq!(error, fault);
    }
}

#[test]
fn faults_latch_across_calls() {
    for fault in [Fault::Power, Fault::Transfer, Fault::Channel] {
        let delayed = fault == Fault::Channel;
        let mut scan = Scanner::cold_start(Model {
            fail: Some(fault),
            ..Model::default()
        })
        .unwrap();
        if delayed {
            assert_eq!(scan.step(), Ok(None));
            assert_eq!(scan.step(), Ok(None));
        }
        assert_eq!(scan.step(), Err(fault));
        assert_eq!(scan.step(), Err(Fault::Stopped));
    }
}
