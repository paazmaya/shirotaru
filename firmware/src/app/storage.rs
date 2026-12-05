//! The persisted settings: `boot_id`, timeouts and the one BLE bond.

use defmt::warn;
use esp_hal::peripherals::FLASH;
use esp_storage::FlashStorage;
use shirotaru_fw_logic::store::{Settings, SettingsStore};

use crate::board;

/// Settings and where they are kept.
pub struct Storage {
    /// `None` if the flash could not be read; settings then last until reboot.
    store: Option<SettingsStore<FlashStorage<'static>>>,
    /// Current values; call [`Self::save`] after changing them.
    pub settings: Settings,
}

impl Storage {
    /// Loads the newest settings.
    pub fn open(flash: FLASH<'static>) -> Self {
        match SettingsStore::open(FlashStorage::new(flash), board::STORAGE_OFFSET) {
            Ok((store, settings)) => Self {
                store: Some(store),
                settings,
            },
            Err(_) => {
                warn!("settings flash is unreadable, using defaults");
                Self {
                    store: None,
                    settings: Settings::default(),
                }
            }
        }
    }

    /// Writes the current values. This stalls the CPU for a few milliseconds,
    /// longer when a sector is erased.
    pub fn save(&mut self) {
        if let Some(store) = &mut self.store
            && store.save(&self.settings).is_err()
        {
            warn!("saving the settings failed");
        }
    }
}
