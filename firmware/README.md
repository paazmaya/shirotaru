# Shirotaru firmware

Rust (`no_std`, Embassy) firmware for the ESP32-C3 in the Shirotaru bo stick.
The specification is [`../plan.md`](../plan.md); this file covers how to work on
the code.

## Layout

| Path                          | Content                                                                   |
| ----------------------------- | ------------------------------------------------------------------------- |
| `../crates/shirotaru-proto`   | Wire messages, framing, CRC, UUIDs, shared constants                      |
| `../crates/shirotaru-fw-logic` | Hardware-free logic: buffers, ACK, timestamps, sync, battery, settings log |
| `src/lib.rs` and its modules  | Portable firmware: sensor drivers, switch wrapper, gateway and follower cores |
| `src/main.rs`, `src/app/`     | Hardware wiring: `esp-hal`, BLE, ESP-NOW, tasks, deep sleep               |
| `src/board.rs`                | All pin assignments and the sensor layout                                 |

The shared crates belong to the Cargo workspace at the repository root.
`firmware/` is a workspace of its own, with its own `Cargo.lock`, and depends on
them by path. The toolchain is pinned in `../rust-toolchain.toml`.

## Wiring

| Signal             | GPIO | Notes                                              |
| ------------------ | ---- | -------------------------------------------------- |
| I²C SDA / SCL      | 6 / 7 | 400 kHz                                           |
| Switch `RESET`     | 10   | `single` only (TCA9543A/PCA9543A at `0x70`)        |
| Button             | 3    | To ground; internal pull-up; wakes from deep sleep |
| Battery divider    | 1    | 100 kΩ / 100 kΩ                                    |
| Follower IMU INT1  | 4    | `paired` follower; wakes from deep sleep           |

In `single`, switch channel 0 is the red end and channel 1 the blue end. In
`paired`, the master is the red end and the follower the blue end.

## Build and flash

Needs `rustup` and [`espflash`](https://github.com/esp-rs/espflash) 4.x. Run
from `firmware/`, with exactly one topology feature. Use `--release`.

```sh
# One board reads both ends
cargo run --release --features topology-single

# Two boards: the same stick ID (0-255) on both
SHIROTARU_STICK_ID=7 cargo run --release --features topology-paired-master
SHIROTARU_STICK_ID=7 cargo run --release --features topology-paired-follower
```

In PowerShell, set `$env:SHIROTARU_STICK_ID = '7'` first.

| Variable                   | Meaning                                                |
| -------------------------- | ------------------------------------------------------ |
| `SHIROTARU_STICK_ID`       | Required for `paired`; default 0 for `single`          |
| `SHIROTARU_ESPNOW_CHANNEL` | Wi-Fi channel 1-13, default 1                          |
| `DEFMT_LOG`                | Log filter, default `info` (`.cargo/config.toml`)      |

`cargo run` flashes over USB-C, writes `partitions.csv` and shows the `defmt`
log. The `nvs` partition holds `boot_id`, the timeouts and the BLE bond, and
flashing the application leaves it in place.

## Tests

Unit tests run on the host. Replace the target with your host triple; without it
Cargo uses the chip target from `.cargo/config.toml`.

```sh
# in firmware/
cargo nextest run --lib --target x86_64-pc-windows-msvc
cargo llvm-cov nextest --lib --target x86_64-pc-windows-msvc --fail-under-lines 95

# in the repository root (shared crates)
cargo nextest run --workspace
cargo llvm-cov nextest --workspace --fail-under-lines 95
```

Line coverage at the time of writing: firmware library 99.3 %, shared crates
98.7 %.

Lint the host code and each of the three topology features (`paired` needs
`SHIROTARU_STICK_ID`):

```sh
cargo clippy --release --features topology-single -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
```

## How it works

### Tasks

| Task             | Roles    | Does                                                           |
| ---------------- | -------- | -------------------------------------------------------------- |
| `imu_task`       | all      | Drains the FIFO(s) every 50 ms                                 |
| `mag_task`       | all      | Polls the magnetometer(s) every 10 ms                          |
| `button_task`    | gateway  | Edge-driven debounce, `press_start` / `press_end`              |
| `tx_buffer_task` | gateway  | Moves batches into the ring buffers; ticks timers              |
| `battery_task`   | gateway  | ADC reading on connect and every 30 s                          |
| `ble_task`       | gateway  | Advertising, pairing, GATT, telemetry stream, `PowerNotice`    |
| `master_task`    | master   | Sync beacon every 1 s; receives follower frames                |
| main             | gateway  | Power: waits for the stillness timeout, shuts down, sleeps     |
| main             | follower | Receives beacons, buffers and forwards packets, sleeps         |

Sensor tasks send `SensorMsg` values over `PACKETS` (depth 8) and never block.
The button task uses `EVENTS` (depth 8). The gateway state (`GatewayCore`,
including 40 KB of ring buffer per end) is a `static RefCell`. Borrow it only
between `await` points. All tasks share one thread-mode executor.

The hardware watchdog (5 s) is fed only after the IMU, magnetometer and buffer
loops have all checked in.

### Pairing and bonding

All characteristics require encryption (LE Secure Connections, Just Works). One
bond is stored. Pairing is open only while none is stored; other centrals are
disconnected. To pair another phone, **hold the button for 5 s while waking or
powering the stick**. Do the same after "forgetting" the stick on the phone.

### Sleep

- **Gateway:** after the idle or active stillness timeout it indicates
  `PowerNotice` (waits up to 500 ms), sends five sleep beacons (`paired`), shuts
  the sensors down, waits for the button to be released and enters deep sleep.
  Only the button wakes it.
- **Follower:** sleeps on the master's flag or after 10 s without beacons. The
  IMU's INT1 line wakes it on motion. With `INT1_FITTED = false` it wakes every
  2 s and listens for 1.2 s instead.

Waking is a reset: `seq` starts at 0 and the gateway takes a new `boot_id`.

### Dependencies

All versions are exact (`=x.y.z`). The `esp-*` crates move as one set; upgrade
them together and rebuild all three variants.

## Issues found during implementation

### Not verified on hardware

Everything above the portable library has only been compiled, linted and packed
into a flash image with `espflash save-image`. Nothing has run on a board.
Check first:

1. **Stack headroom.** Static RAM leaves about 28 KB of stack on the `paired`
   master (about 99 KB `single`, 135 KB follower). BLE pairing does elliptic
   curve work on it. Heap sizes (72 / 96 KB) follow the plan and are not
   measured. No heap statistics or stack watermark check is implemented.
2. **Coexistence on the master.** Wi-Fi uses minimum modem sleep, which ESP-IDF
   coexistence requires. ESP-NOW loss and latency with BLE streaming are
   unknown (the Phase 1 spike).
3. **I²C at 400 kHz** over the long cables, the switch, and the bit-banged bus
   clear.
4. **Deep sleep.** Wake by button and INT1, and the sleep current. The button
   relies on the internal pull-up, which `esp-hal` keeps and holds in sleep, but
   it advises an external pull-up for a low-level wake pin. Add one (10 kΩ) if
   the stick wakes by itself.
5. **BLE with real phones:** pairing, reconnection with private addresses, the
   one-bond rule, connection parameters and MTU.
6. **QMC5883L reading.** The driver reads status and data in one burst from
   register `0x06` using the pointer roll-over mode. Verify it, the sensitivity
   and the axis directions against the actual module.

### Deviations from the plan

- **Not standalone:** shared code lives in `../crates/`, following the
  repository layout of the plan.
- **Fixed-width samples:** sample arrays are serialised as little-endian `i16`
  pairs, not `postcard` varints, which could exceed the size cap.
- **Ring buffers are 40 KB per end,** not about 23 KB: the estimate does not
  cover framing and headers for 15 s.
- **Wire additions** (protocol version 1.0): `stick_id` in `ImuPacket` and
  `MagPacket`; `mag` in `FollowerInfo`; `imu_batch` and `packet_ms` in
  `SyncBeacon`; magnetometer rate, range and sensitivity per end and
  `pairing_open` in `DeviceInfo`; `bad_frames` in `Diagnostics`. The app must
  match `shirotaru-proto`.
- **`paired` numbering:** the master renumbers the blue `seq`, and the follower
  also sends `Diagnostics`.
- **Battery sampling** is not synchronised to avoid radio bursts (the average
  and hysteresis have to cover it). The charging flag is always unknown.
- **Missing:** `embedded-test` and QEMU tests, CI workflows and `deny.toml`.

### Choices the plan did not cover

- Unacknowledged data is sent again after 5 s without ACK progress.
- Telemetry starts only after `Claim` and subscription, and not below an ATT MTU
  of 100.
- `Release` discards the backlog. Button events are not acknowledged.
- Stillness timeouts are accepted from 10 s to 1 hour.
- The pin map above.

### Limitations

- The 3 °/s stillness threshold applies to raw gyroscope counts. A larger
  zero-rate offset would stop the stick from ever sleeping.
- The follower timestamps a beacon when its main loop handles it, not when the
  radio receives it. A transmission in progress adds jitter to the sync.
- Without INT1, the follower is awake for 1.2 s of every 3.2 s or so while the
  master sleeps, which costs battery.
- A magnetometer is detected only at start-up.
- Saving settings stalls the CPU while flash is written or erased.
- The partition table assumes 4 MB of flash.
- Coverage measures the portable code only, not `src/app/`.

### Dependency problems

- `esp-radio` is a beta (`1.0.0-beta.1`).
- `trouble-host` stays at 0.7.0 and `bt-hci` at 0.9.0: `trouble-host` 0.8 does
  not fit this `esp-radio` release.
- `trouble-host` 0.7.0 does not compile its GATT server macro with `security`
  unless the unused `central` feature is also enabled.
