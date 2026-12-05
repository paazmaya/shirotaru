//! Fakes shared by the unit tests: a register-level I²C bus and a delay.

use std::collections::{HashMap, VecDeque};

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::{Error, ErrorKind, ErrorType, I2c, Operation};

use crate::hal::{BusControl, BusRecover, Clock};

/// Address of the I²C switch in tests.
const SWITCH: u8 = 0x70;

#[derive(Debug, PartialEq)]
pub struct Nack;

impl Error for Nack {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

/// Register map of one device.
#[derive(Default)]
pub struct Device {
    regs: HashMap<u8, u8>,
    /// Bytes returned for reads that start at a FIFO-like register.
    streams: HashMap<u8, VecDeque<u8>>,
    /// Every `(register, value)` written.
    pub writes: Vec<(u8, u8)>,
}

impl Device {
    pub fn set(&mut self, reg: u8, value: u8) -> &mut Self {
        self.regs.insert(reg, value);
        self
    }

    pub fn set_all(&mut self, reg: u8, values: &[u8]) -> &mut Self {
        for (i, v) in values.iter().enumerate() {
            self.regs.insert(reg + i as u8, *v);
        }
        self
    }

    pub fn stream(&mut self, reg: u8, values: &[u8]) -> &mut Self {
        self.streams.entry(reg).or_default().extend(values);
        self
    }

    pub fn written(&self, reg: u8) -> Option<u8> {
        self.writes.iter().rev().find(|w| w.0 == reg).map(|w| w.1)
    }

    pub fn stream_len(&self, reg: u8) -> usize {
        self.streams.get(&reg).map_or(0, VecDeque::len)
    }
}

#[derive(Default)]
pub struct FakeBus {
    devices: HashMap<u8, Device>,
    pub switch_writes: Vec<u8>,
    /// Number of coming transactions that fail.
    pub fail_next: u32,
    /// Transactions that succeed before `fail_next` applies.
    pub succeed_first: u32,
    pub clears: u32,
    pub switch_resets: u32,
}

impl FakeBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// The device at `address`, created on first use.
    pub fn device(&mut self, address: u8) -> &mut Device {
        self.devices.entry(address).or_default()
    }
}

impl ErrorType for FakeBus {
    type Error = Nack;
}

impl I2c for FakeBus {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Nack> {
        if self.succeed_first > 0 {
            self.succeed_first -= 1;
        } else if self.fail_next > 0 {
            self.fail_next -= 1;
            return Err(Nack);
        }
        if address == SWITCH {
            for op in operations {
                if let Operation::Write(bytes) = op {
                    self.switch_writes.extend_from_slice(bytes);
                }
            }
            return Ok(());
        }
        let device = self.devices.get_mut(&address).ok_or(Nack)?;
        let mut pointer = 0u8;
        for op in operations {
            match op {
                Operation::Write(bytes) => {
                    if let Some((reg, values)) = bytes.split_first() {
                        pointer = *reg;
                        for (i, v) in values.iter().enumerate() {
                            device.writes.push((reg + i as u8, *v));
                            device.regs.insert(reg + i as u8, *v);
                        }
                    }
                }
                Operation::Read(out) => {
                    if let Some(stream) = device.streams.get_mut(&pointer) {
                        for byte in out.iter_mut() {
                            *byte = stream.pop_front().unwrap_or(0);
                        }
                    } else {
                        for (i, byte) in out.iter_mut().enumerate() {
                            let reg = pointer.wrapping_add(i as u8);
                            *byte = device.regs.get(&reg).copied().unwrap_or(0);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl BusRecover for FakeBus {
    async fn recover(&mut self) {
        self.clears += 1;
    }
}

impl BusControl for FakeBus {
    async fn clear_bus(&mut self) {
        self.clears += 1;
    }
    async fn reset_switch(&mut self) {
        self.switch_resets += 1;
    }
}

/// Delay that returns at once.
pub struct NoDelay;

impl DelayNs for NoDelay {
    async fn delay_ns(&mut self, _ns: u32) {}
}

/// Clock that advances by `step` on every reading.
pub struct StepClock {
    now: core::cell::Cell<u64>,
    step: u64,
}

impl StepClock {
    pub fn new(step: u64) -> Self {
        Self {
            now: core::cell::Cell::new(0),
            step,
        }
    }
}

impl Clock for StepClock {
    fn now_us(&self) -> u64 {
        self.now.set(self.now.get() + self.step);
        self.now.get()
    }
}
