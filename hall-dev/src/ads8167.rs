//! Four-channel bench protocol for the ADS8167 (SBAS817D, manual mode).
//! All times are monotonic nanoseconds. A board adapter must enforce the
//! electrical interlock and SPI timing described in hardware/four-key.

use crate::{KEYS, SCAN_HZ};

pub const SLOT_NS: u64 = 1_000_000_000 / (SCAN_HZ as u64 * KEYS as u64 * 2);
const NOP: [u8; 3] = [0; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Power,
    Ready,
    Transfer,
    TestPattern,
    Register(u8),
    Channel,
    Timing,
    Stopped,
}

pub struct Reply {
    pub bytes: [u8; 3],
    pub cs_fall_ns: u64,
    pub cs_rise_ns: u64,
}

/// The adapter owns GP17 and must restore CS high even on transfer failure.
/// Check READY with CS high. Capture any AVDD_OK falling edge until power off.
pub trait Bus {
    fn power_good(&self) -> bool;
    fn delay_us(&mut self, us: u32);
    fn reset_low(&mut self, asserted: bool);
    fn ready(&self) -> bool;
    /// Wait for the requested slot and check READY and power again immediately
    /// before CS falls. Shift three bytes under one CS, mode 0, 4 MHz, MSB first.
    fn transfer(&mut self, tx: [u8; 3], start_ns: u64) -> Result<Reply, Fault>;
    fn now_ns(&self) -> u64;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Reading {
    pub key: usize,
    pub code: u16,
    pub aperture_ns: u64,
    pub retain: bool,
}

pub struct Scanner<B> {
    bus: B,
    next_ns: u64,
    last_rise: Option<u64>,
    slot: usize,
    discard: u8,
    stopped: bool,
}

impl<B: Bus> Scanner<B> {
    /// Call only after a verified cold start and stable loaded rails.
    /// On a power fault remove USB and verify AVDD <= 0.7 V before restarting.
    pub fn cold_start(mut bus: B) -> Result<Self, Fault> {
        if !bus.power_good() {
            return Err(Fault::Power);
        }
        bus.delay_us(10_000);
        bus.reset_low(true);
        bus.delay_us(1);
        bus.reset_low(false);
        bus.delay_us(4_000);
        if !bus.power_good() {
            return Err(Fault::Power);
        }
        if !bus.ready() {
            return Err(Fault::Ready);
        }
        let mut scan = Self {
            next_ns: bus.now_ns().checked_add(SLOT_NS).ok_or(Fault::Timing)?,
            bus,
            last_rise: None,
            slot: 0,
            discard: 2,
            stopped: false,
        };
        scan.frame([0x08, 0, 0xaa])?;
        scan.frame([0x08, 0x10, 1])?;
        if scan.frame(NOP)?.bytes[..2] != [0xa5, 0xa5] {
            return Err(Fault::TestPattern);
        }
        scan.frame([0x08, 0x10, 0x10])?;
        // Power controls, tagged data, parity, manual mode, inputs and COM.
        for (address, expected) in [
            (4, 0),
            (0x10, 0x10),
            (0x11, 0),
            (0x1c, 0),
            (0x24, 0),
            (0x27, 0),
        ] {
            scan.frame([0x10, address, 0])?;
            if scan.frame(NOP)?.bytes[0] != expected {
                return Err(Fault::Register(address));
            }
        }
        Ok(scan)
    }

    fn frame(&mut self, tx: [u8; 3]) -> Result<Reply, Fault> {
        if !self.bus.power_good() {
            return Err(Fault::Power);
        }
        let reply = self.bus.transfer(tx, self.next_ns)?;
        if !self.bus.power_good() {
            return Err(Fault::Power);
        }
        let start = reply.cs_fall_ns;
        let end = reply.cs_rise_ns;
        self.next_ns = self.next_ns.checked_add(SLOT_NS).ok_or(Fault::Timing)?;
        // Reject missed slots and early reads of stale conversions. The
        // adapter also checks individual clock edges and quiet windows.
        if start < self.next_ns - SLOT_NS
            || end >= self.next_ns
            || end.saturating_sub(start) < 6_000
            || self
                .last_rise
                .is_some_and(|t| start.saturating_sub(t) <= 1_200)
        {
            return Err(Fault::Timing);
        }
        self.last_rise = Some(end);
        Ok(reply)
    }

    /// Clock one slot. Keep first readings for settling diagnostics only.
    /// Any fault invalidates the pipeline until a new cold start.
    pub fn step(&mut self) -> Result<Option<Reading>, Fault> {
        if self.stopped {
            return Err(Fault::Stopped);
        }
        self.stopped = true;
        let slot = self.slot;
        let command = if slot % 2 == 0 {
            [0x08, 0x1d, (slot / 2) as u8]
        } else {
            NOP
        };
        let previous = self.last_rise;
        let reply = self.frame(command)?;
        // During frame n the previous aperture shifts out. The command
        // takes effect only after this frame's rising CS samples the old mux.
        self.slot = (slot + 1) % (2 * KEYS);
        let reading = if self.discard > 0 {
            self.discard -= 1;
            None
        } else {
            let key = (slot / 2 + KEYS - 1) % KEYS;
            if usize::from(reply.bytes[2] >> 4) != key {
                return Err(Fault::Channel);
            }
            Some(Reading {
                key,
                code: u16::from_be_bytes([reply.bytes[0], reply.bytes[1]]),
                aperture_ns: previous.ok_or(Fault::Timing)?,
                retain: slot % 2 == 1,
            })
        };
        self.stopped = false;
        Ok(reading)
    }
}
