//! Power-loss-safe settings log in two flash sectors.
//!
//! Records are appended to one sector; when it is full the other sector is
//! erased and used. The newest record with a valid CRC wins, so an interrupted
//! write or erase leaves the previous settings intact.

use embedded_storage::nor_flash::NorFlash;
use serde::{Deserialize, Serialize};
use shirotaru_proto::{TIMEOUT_DEFAULT_S, crc16};

/// Erase unit.
pub const SECTOR_SIZE: u32 = 4096;
/// Flash region used: two sectors.
pub const REGION_SIZE: u32 = 2 * SECTOR_SIZE;
const SLOT: usize = 128;
const SLOTS_PER_SECTOR: u32 = SECTOR_SIZE / SLOT as u32;
const MAGIC: [u8; 2] = *b"SH";
/// Magic, payload length, reserved, generation.
const HEADER: usize = 8;

/// The single stored BLE bond.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BondRecord {
    /// Peer address, little-endian as on the wire.
    pub addr: [u8; 6],
    /// HCI address type of `addr`: 0 public, 1 random.
    pub addr_kind: u8,
    /// Identity resolving key, if the peer uses private addresses.
    pub irk: Option<[u8; 16]>,
    /// Long-term key.
    pub ltk: [u8; 16],
    /// Security level: 0 none, 1 encrypted, 2 authenticated.
    pub security_level: u8,
    /// The key is bonded.
    pub is_bonded: bool,
}

/// Everything that survives a power cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Counter incremented on every boot and wake.
    pub boot_id: u32,
    /// Idle stillness timeout.
    pub idle_timeout_s: u16,
    /// Active stillness timeout.
    pub active_timeout_s: u16,
    /// Bonded phone.
    pub bond: Option<BondRecord>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            boot_id: 0,
            idle_timeout_s: TIMEOUT_DEFAULT_S,
            active_timeout_s: TIMEOUT_DEFAULT_S,
            bond: None,
        }
    }
}

#[repr(C, align(4))]
struct Slot([u8; SLOT]);

fn parse(slot: &Slot) -> Option<(u32, Settings)> {
    let raw = &slot.0;
    if raw[..2] != MAGIC {
        return None;
    }
    let len = usize::from(raw[2]);
    let crc_at = HEADER + len;
    if crc_at + 2 > SLOT
        || crc16(&raw[..crc_at]) != u16::from_le_bytes([raw[crc_at], raw[crc_at + 1]])
    {
        return None;
    }
    let generation = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
    let settings = postcard::from_bytes(&raw[HEADER..crc_at]).ok()?;
    Some((generation, settings))
}

/// Why saving failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError<E> {
    /// Flash access failed.
    Flash(E),
    /// The settings do not fit a slot.
    Encode,
}

/// The settings log.
#[derive(Debug)]
pub struct SettingsStore<F> {
    flash: F,
    base: u32,
    generation: u32,
    /// Slot index (0..2·slots-per-sector) of the newest record.
    newest: Option<u32>,
}

impl<F: NorFlash> SettingsStore<F> {
    /// Opens the region at `base` (sector aligned) and returns the newest
    /// settings, or the defaults.
    pub fn open(mut flash: F, base: u32) -> Result<(Self, Settings), F::Error> {
        let mut best: Option<(u32, u32, Settings)> = None;
        let mut slot = Slot([0; SLOT]);
        for index in 0..2 * SLOTS_PER_SECTOR {
            flash.read(base + index * SLOT as u32, &mut slot.0)?;
            if let Some((generation, settings)) = parse(&slot)
                && best.is_none_or(|(g, _, _)| generation > g)
            {
                best = Some((generation, index, settings));
            }
        }
        let store = Self {
            flash,
            base,
            generation: best.map_or(0, |b| b.0),
            newest: best.map(|b| b.1),
        };
        Ok((store, best.map(|b| b.2).unwrap_or_default()))
    }

    /// The flash driver.
    pub fn flash_mut(&mut self) -> &mut F {
        &mut self.flash
    }

    /// Releases the flash driver.
    pub fn release(self) -> F {
        self.flash
    }

    fn is_blank(&mut self, index: u32) -> Result<bool, F::Error> {
        let mut slot = Slot([0; SLOT]);
        self.flash
            .read(self.base + index * SLOT as u32, &mut slot.0)?;
        Ok(slot.0.iter().all(|&b| b == 0xFF))
    }

    /// The slot for the next record, erasing the other sector if needed.
    fn free_slot(&mut self) -> Result<u32, F::Error> {
        let other = match self.newest {
            Some(newest) => {
                let sector = newest / SLOTS_PER_SECTOR;
                let sector_end = (sector + 1) * SLOTS_PER_SECTOR;
                for index in newest + 1..sector_end {
                    if self.is_blank(index)? {
                        return Ok(index);
                    }
                }
                1 - sector
            }
            None => 0,
        };
        let from = self.base + other * SECTOR_SIZE;
        self.flash.erase(from, from + SECTOR_SIZE)?;
        Ok(other * SLOTS_PER_SECTOR)
    }

    /// Appends a new record.
    pub fn save(&mut self, settings: &Settings) -> Result<(), StoreError<F::Error>> {
        let mut slot = Slot([0xFF; SLOT]);
        let len = postcard::to_slice(settings, &mut slot.0[HEADER..SLOT - 2])
            .map_err(|_| StoreError::Encode)?
            .len();
        let generation = self.generation.wrapping_add(1);
        slot.0[..2].copy_from_slice(&MAGIC);
        slot.0[2] = len as u8;
        slot.0[4..8].copy_from_slice(&generation.to_le_bytes());
        let crc = crc16(&slot.0[..HEADER + len]).to_le_bytes();
        slot.0[HEADER + len..HEADER + len + 2].copy_from_slice(&crc);

        let index = self.free_slot().map_err(StoreError::Flash)?;
        self.flash
            .write(self.base + index * SLOT as u32, &slot.0)
            .map_err(StoreError::Flash)?;
        self.generation = generation;
        self.newest = Some(index);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use embedded_storage::nor_flash::{ErrorType, NorFlashError, NorFlashErrorKind, ReadNorFlash};

    use super::*;

    const BASE: u32 = SECTOR_SIZE;

    #[derive(Debug, PartialEq)]
    struct Broken;
    impl NorFlashError for Broken {
        fn kind(&self) -> NorFlashErrorKind {
            NorFlashErrorKind::Other
        }
    }

    /// NOR semantics: erase sets all bits, writes can only clear them.
    #[derive(Debug)]
    struct Flash {
        data: Vec<u8>,
        erases: u32,
        fail_read: bool,
        fail_write: bool,
        fail_erase: bool,
    }

    impl Flash {
        fn new() -> Self {
            Self {
                data: vec![0; 3 * SECTOR_SIZE as usize],
                erases: 0,
                fail_read: false,
                fail_write: false,
                fail_erase: false,
            }
        }
    }

    impl ErrorType for Flash {
        type Error = Broken;
    }

    impl ReadNorFlash for Flash {
        const READ_SIZE: usize = 4;
        fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Broken> {
            if self.fail_read {
                return Err(Broken);
            }
            let at = offset as usize;
            bytes.copy_from_slice(&self.data[at..at + bytes.len()]);
            Ok(())
        }
        fn capacity(&self) -> usize {
            self.data.len()
        }
    }

    impl NorFlash for Flash {
        const WRITE_SIZE: usize = 4;
        const ERASE_SIZE: usize = SECTOR_SIZE as usize;
        fn erase(&mut self, from: u32, to: u32) -> Result<(), Broken> {
            if self.fail_erase {
                return Err(Broken);
            }
            self.erases += 1;
            self.data[from as usize..to as usize].fill(0xFF);
            Ok(())
        }
        fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Broken> {
            if self.fail_write {
                return Err(Broken);
            }
            assert_eq!((offset % 4, bytes.len() % 4), (0, 0));
            for (cell, byte) in self.data[offset as usize..].iter_mut().zip(bytes) {
                assert_eq!(*cell, 0xFF, "write to a used cell");
                *cell &= byte;
            }
            Ok(())
        }
    }

    fn settings(boot_id: u32) -> Settings {
        Settings {
            boot_id,
            bond: Some(BondRecord {
                addr: [1; 6],
                addr_kind: 1,
                irk: Some([2; 16]),
                ltk: [3; 16],
                security_level: 1,
                is_bonded: true,
            }),
            ..Settings::default()
        }
    }

    #[test]
    fn empty_flash_gives_defaults() {
        let (store, loaded) = SettingsStore::open(Flash::new(), BASE).unwrap();
        assert_eq!(loaded, Settings::default());
        assert_eq!(loaded.idle_timeout_s, 60);
        assert_eq!(store.release().capacity(), 3 * 4096);
    }

    #[test]
    fn newest_record_survives_reopen_and_sector_rotation() {
        let (mut store, _) = SettingsStore::open(Flash::new(), BASE).unwrap();
        for boot in 1..=100 {
            store.save(&settings(boot)).unwrap();
            let flash = store.release();
            let (reopened, loaded) = SettingsStore::open(flash, BASE).unwrap();
            assert_eq!(loaded, settings(boot));
            store = reopened;
        }
        let flash = store.release();
        // 32 records per sector: erased at records 1, 33, 65 and 97.
        assert_eq!(flash.erases, 4);
        assert!(
            flash.data[..4096].iter().all(|&b| b == 0),
            "outside untouched"
        );
    }

    #[test]
    fn torn_and_corrupt_writes_are_skipped() {
        let (mut store, _) = SettingsStore::open(Flash::new(), BASE).unwrap();
        store.save(&settings(1)).unwrap();
        store.save(&settings(2)).unwrap();
        // Corrupt the second record and leave junk in the third slot.
        store.flash_mut().data[BASE as usize + SLOT + 9] ^= 0x01;
        store.flash_mut().data[BASE as usize + 2 * SLOT] = 0;
        let (mut store, loaded) = SettingsStore::open(store.release(), BASE).unwrap();
        assert_eq!(loaded, settings(1));
        store.save(&settings(3)).unwrap();
        let (_, loaded) = SettingsStore::open(store.release(), BASE).unwrap();
        assert_eq!(loaded, settings(3));
    }

    #[test]
    fn bad_length_field_is_rejected() {
        let mut slot = Slot([0xFF; SLOT]);
        slot.0[..2].copy_from_slice(&MAGIC);
        assert!(parse(&slot).is_none());
    }

    #[test]
    fn flash_errors_are_reported() {
        let mut broken = Flash::new();
        broken.fail_read = true;
        assert_eq!(SettingsStore::open(broken, BASE).err(), Some(Broken));

        let (mut store, _) = SettingsStore::open(Flash::new(), BASE).unwrap();
        store.flash_mut().fail_erase = true;
        assert_eq!(store.save(&settings(1)), Err(StoreError::Flash(Broken)));
        store.flash_mut().fail_erase = false;
        store.flash_mut().fail_write = true;
        assert_eq!(store.save(&settings(1)), Err(StoreError::Flash(Broken)));
        store.flash_mut().fail_write = false;
        store.save(&settings(1)).unwrap();
        store.flash_mut().fail_read = true;
        assert_eq!(store.save(&settings(2)), Err(StoreError::Flash(Broken)));
        assert_eq!(Broken.kind(), NorFlashErrorKind::Other);
    }
}
