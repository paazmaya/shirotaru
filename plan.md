# bo-sensor — ESP32 Bo Stick Sensor and Flutter App: Implementation Specification


## 🧭 0. Overview

**bo-sensor** measures the motion of a bo (a 6-shaku wooden staff) with two IMU sensors, one at each end. The sensors are read either by **one ESP32-C3 wired to both IMUs** or by **two paired ESP32-C3 boards**, one per end. The variant is chosen at firmware build time ([§1.2](#12-topologies-build-time-setting)). A phone app records sessions, replays them in 2D charts and 3D, and runs audio-cued training drills: thrust-angle drills and kata comparison.

### Goals

- Record raw 6-DoF IMU data from both ends of the stick at a fixed rate with a shared timebase.
- Do all fusion, scoring and analysis in the app (Rust core through `flutter_rust_bridge`). The firmware only samples, timestamps, buffers and transmits.
- Give audio-only feedback during practice, so the user does not need to look at the phone.
- Keep everything on the device: one implicit user, no accounts, no cloud.
- Export sessions as CSV (optionally zipped). Re-import them on any platform, including the web build.

### Non-goals

- Absolute position tracking. 6-DoF IMUs give orientation reliably, not position (see [§2.3](#23-what-the-trail-means)).
- Haptic feedback (decision Q9).
- User accounts, profiles, cloud sync or sharing (decisions Q3, Q4).
- Magnetometer-based absolute heading.

### Glossary

| Term                  | Meaning                                                                                                                                               |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Shomen**            | The main (front) wall of the dojo. Defines the room's forward direction.                                                                              |
| **Floor-zero**        | One-time calibration with the stick lying on the floor. Fixes the body-to-room rotation.                                                              |
| **Session-zero**      | Short re-zero at the start of every session. Resets yaw drift (decision Q2).                                                                          |
| **Red / Blue end**    | The two stick ends, each with one IMU. In the floor-zero pose red points at shomen and blue points at the user.                                       |
| **Topology**          | Firmware build-time setting: `single` (one ESP32-C3, two wired IMUs) or `paired` (two ESP32-C3s, one IMU each).                                       |
| **Master / Follower** | Roles in `paired`. The master is at the red end: it is the BLE gateway and time-sync master. The follower is at the blue end and syncs to the master. |
| **Gateway**           | The board the phone connects to over BLE: the only board in `single`, the master in `paired`.                                                         |
| **Burst / packet**    | One transmission unit of IMU samples (≈100 ms, see [§3](#-3-wire-protocol)).                                                                          |

## 🔩 1. Hardware and System Architecture

### 1.1 Bill of materials (per stick)

| Item                         | `single`                                                                          | `paired`                                                                  | Notes                                                                                                                                                                                                                                                                                                                                 |
| ---------------------------- | --------------------------------------------------------------------------------- | ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ESP32-C3 module/board        | 1                                                                                 | 2                                                                         | Single-core RISC-V, BLE 5 + Wi-Fi (ESP-NOW). Built-in USB-Serial-JTAG, so `probe-rs` works without an external probe. `single`: mounted in the **centre of the stick next to the battery**. `paired`: one at each end.                                                                                                                |
| GY-LSM6DS3 IMU breakout      | 2                                                                                 | 2                                                                         | Bought separately from the ESP boards. Mounted **3 cm from each tip** in both topologies. 6-DoF accelerometer + gyroscope with on-chip FIFO. Many "GY-LSM6DS3" boards carry the **LSM6DS3TR-C**; firmware must check `WHO_AM_I` (`0x69` = LSM6DS3, `0x6A` = LSM6DS3TR-C) and support both. The original LSM6DS3 is marked NRND by ST. |
| Push button                  | 1                                                                                 | 1                                                                         | On the button face. In `single` it is wired to the only board. In `paired` it is wired to the **master** (assumed; see [§11](#-11-remaining-open-questions)).                                                                                                                                                                         |
| Battery                      | 1                                                                                 | 1                                                                         | **One shared battery in the centre of the stick.** The gateway measures its voltage through an ADC divider.                                                                                                                                                                                                                           |
| Wiring along the stick       | two ~87 cm branches from the centre: 3V3 + GND + IMU bus to each tip; button wire | power from the centre to each end (+ button line to the master if needed) | `single`: each IMU's data bus runs from the centre to its tip (see the bus note below). `paired`: data between the boards goes over ESP-NOW.                                                                                                                                                                                          |
| Protection and passive parts | see [§1.1.1](#111-protection-and-passive-components)                              | see [§1.1.1](#111-protection-and-passive-components)                      | Needed so the battery, the radio's current peaks and the long cables cannot damage the boards.                                                                                                                                                                                                                                        |

**`single` bus wiring.** The ESP and battery sit in the centre and the IMUs at the tips, so each IMU is about 87 cm (half the stick minus 3 cm) from the ESP, in opposite directions. The C3 has **one** general-purpose I²C controller and **one** general-purpose SPI controller. Options, decided by the Phase 1 spike:

- **A. Separate buses (preferred):** red IMU on I²C, blue IMU on SPI, or the other way round. Each bus is a short point-to-point link with no star branch, the IMU addresses don't matter, and a fault on one cable cannot take down the other sensor. The cost is two driver paths in firmware, both behind the same `ImuRead` trait.
- **B. One I²C bus in a star:** the two IMUs use different addresses (`SA0` low = `0x6A`, high = `0x6B`). Run at 100 kHz with 2.2 kΩ pull-ups at the ESP and twisted pairs (SDA+GND, SCL+GND). The two branches add up to ~175 cm of bus capacitance, which is close to the I²C 400 pF limit, so this is the riskier option.
- **C. One SPI bus in a star:** shared SCK/MOSI/MISO with two chip-select pins, ≤1 MHz.
- Phase 1 prototypes the chosen option on full-length cables before committing.

The sensors sit **3 cm from each tip**. These lever arms are compile-time constants in `bo-proto`, and the 3D mesh colours the same 3 cm. The ESP's position does not affect the fusion; only the IMU positions matter.

#### 1.1.1 Protection and passive components

These are starting values. Before ordering, check them against the **schematics of the actual modules bought**: many ESP32-C3 boards already have an LDO, an input capacitor and USB ESD protection, and many GY-LSM6DS3 boards already have an LDO and 4.7–10 kΩ I²C pull-ups. The battery is assumed to be **1S Li-ion/LiPo** (3.0–4.2 V); its type and capacity are still open (O3).

| Part                               | Qty `single`          | Qty `paired`   | Value / example                                                                          | Where                                                           | Why                                                                                                                                                                                                                                                                  |
| ---------------------------------- | --------------------- | -------------- | ---------------------------------------------------------------------------------------- | --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Protected cell or protection board | 1                     | 1              | Cell with built-in PCM, or a DW01A + FS8205 board                                        | At the battery                                                  | Stops over-discharge, overcharge and short-circuit. An unprotected Li-ion cell must never be used.                                                                                                                                                                   |
| Charger with USB-C                 | 1                     | 1              | TP4056 module _with_ protection (6-pin variant), charge current set to ≤0.5C of the cell | Centre, at the battery                                          | Safe CC/CV charging. A TP4056 is not a power-path charger: either switch the load off while charging, or use a power-path charger (e.g. MCP73871).                                                                                                                   |
| Power switch                       | 1                     | 1              | Slide switch rated ≥1 A                                                                  | After the protection board                                      | Turns the stick fully off for storage and transport.                                                                                                                                                                                                                 |
| Resettable fuse (PTC)              | 1                     | 1              | ~500–750 mA hold current                                                                 | Battery + output, after the switch                              | Limits current if a long cable is crushed or shorted.                                                                                                                                                                                                                |
| Reverse-polarity protection        | 1                     | 1              | P-MOSFET (e.g. AO3401) with a 100 kΩ gate-to-source resistor, or an ideal-diode IC       | After the fuse                                                  | A reversed connector cannot destroy the regulator or ESP.                                                                                                                                                                                                            |
| Battery/USB OR-ing diode           | 1                     | 2              | Ideal diode (e.g. LM66100) or low-Vf Schottky (e.g. SS14)                                | Between the battery line and each ESP board's 5V/VBUS pin       | **Never connect the battery straight to a dev board's 5V pin**: with USB plugged in, USB 5 V would back-feed into the battery (and the battery into the computer). The diode lets USB and battery share the board's LDO safely.                                      |
| 3.3 V regulator                    | 0–1                   | 0–2            | Use the ESP board's own LDO if it is rated ≥500 mA; otherwise an AP2112K-3.3 (600 mA)    | Per ESP                                                         | Radio transmit peaks reach ~350 mA. Weak LDOs (e.g. HT7333, 250 mA) cause brown-outs.                                                                                                                                                                                |
| Bulk capacitor, ESP 3V3            | 1                     | 2              | 100 µF low-ESR (≥10 V) + 10 µF ceramic                                                   | Close to the ESP module's 3V3/GND                               | Supplies the radio's current peaks; prevents brown-out resets.                                                                                                                                                                                                       |
| Regulator input capacitor          | 1                     | 2              | 10 µF ceramic                                                                            | At the LDO input                                                | Keeps the LDO stable, especially with long supply wires (`paired`).                                                                                                                                                                                                  |
| IMU decoupling                     | 2                     | 2              | 100 nF ceramic at VDD and at VDDIO + 10 µF ceramic                                       | On or right next to each IMU breakout                           | Each IMU is at the end of a long wire; local charge prevents supply dips and noise in the readings.                                                                                                                                                                  |
| I²C pull-ups (if I²C is used)      | 2 per bus             | 2              | 2.2 kΩ to 3V3                                                                            | At the ESP end of the bus                                       | Strong enough for long-cable capacitance. Account for module pull-ups in parallel and keep the total ≥1.5 kΩ (≤3 mA sink current).                                                                                                                                   |
| Series damping resistors           | 1 per bus line        | 1 per bus line | 33–100 Ω                                                                                 | At the driving end: SCL/SCK/MOSI/CS at the ESP, MISO at the IMU | Damps ringing and reflections on the ~87 cm cables and limits current if a line is shorted.                                                                                                                                                                          |
| ESD protection on cable lines      | 1 array per cable end | as needed      | Low-capacitance TVS array (e.g. PESD5V0S2BT, TPD4E05U06)                                 | Where each cable meets a board                                  | The stick is handled and struck; long exposed wires collect ESD that can kill GPIOs.                                                                                                                                                                                 |
| Button resistors and capacitor     | 1 set                 | 1 set          | 10 kΩ pull-up to 3V3, 1 kΩ series to the GPIO, optional 100 nF to GND                    | Near the ESP                                                    | The series resistor protects the GPIO against ESD on the button wire. Firmware still debounces. **Do not use the C3 strapping pins (GPIO2, GPIO8, GPIO9) for the button**, or a press at boot puts the chip into download mode.                                      |
| Battery voltage divider            | 1                     | 1              | 2 × 100 kΩ 1% + 100 nF ceramic at the ADC pin                                            | Gateway; ADC1 pin (GPIO0–4)                                     | Scales 4.2 V to ~2.1 V, within the ADC's range. The capacitor gives the ADC sample-and-hold a low source impedance. Draws ~21 µA all the time; optionally switch it with a P-MOSFET to save power in deep sleep. ADC2 cannot be used reliably while the radio is on. |
| Keyed connectors                   | per cable end         | per cable end  | JST-PH (power) / JST-SH (signals), polarised                                             | All inter-board cables                                          | Prevents plugging a cable in backwards or into the wrong socket. Add strain relief, because the stick vibrates and gets struck.                                                                                                                                      |
| Wire                               | —                     | —              | Power ≥26 AWG; signals 28–30 AWG twisted with GND                                        | Along the stick                                                 | Keeps the voltage drop small at ~350 mA peaks; twisting reduces crosstalk and noise pickup.                                                                                                                                                                          |

**Rules:**

- Power the IMUs **only from 3V3**, never from raw battery voltage. The LSM6DS3 VDD absolute maximum is 4.8 V, and its I/O lines must not exceed VDDIO + 0.3 V.
- No 5 V logic anywhere.
- Before the first power-up, measure every rail with a multimeter, using a current-limited bench supply (e.g. 3.7 V, 300 mA limit) instead of the battery.

### 1.2 Topologies (build-time setting)

The firmware is **one crate built in three variants**. Each variant is selected by exactly one Cargo feature; a `compile_error!` guard rejects zero or several:

| Feature                    | ESPs | Board role                                                                                                                   | Radio use                         | Clock sync                   |
| -------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------- | --------------------------------- | ---------------------------- |
| `topology-single`          | 1    | Gateway. Reads both IMUs (red-end IMU and blue-end IMU, told apart by bus address or CS pin, which are build-time constants) | BLE only                          | None needed: one MCU clock   |
| `topology-paired-master`   | 2    | Red end: gateway, sync master, aggregator, reads its own IMU                                                                 | BLE + ESP-NOW                     | Sends sync beacons           |
| `topology-paired-follower` | 2    | Blue end: reads its own IMU and forwards packets to the master                                                               | ESP-NOW only (no BLE advertising) | Follows the master's beacons |

- **Stick ID (`paired` only).** The paired variants also need a build-time stick ID. Set `BO_STICK_ID` in the environment or in `.cargo/config.toml` `[env]`; read it with `env!` in the paired variants, where it is required, and with `option_env!` (default `0`) in `single`, where it only names the device. Beacons and packets carry this ID. A follower accepts only the master with the same ID, so two sticks in one dojo never cross-pair. The follower learns the master's MAC from the first matching beacon, so no MAC needs to be hard-coded. The BLE advertising name includes the ID (e.g. `bo-sensor-7`), so the phone can tell sticks apart in either topology.
- **Fixed convention: master = red end.** This keeps the frame, the 3D legend and the CSV `end` column the same in both topologies without another setting.
- The firmware reports its topology in `DeviceInfo`. The app adapts: in `single` it hides sync-quality indicators and never waits for a second board.
- Build examples: `cargo build --release --features topology-single` and `BO_STICK_ID=7 cargo build --release --features topology-paired-master`.

**`single` data flow:**

```
 Red-end IMU (tip −3 cm) ◄═══ ~87 cm bus ═══╗                       ╔═══ ~87 cm bus ═══► Blue-end IMU (tip −3 cm)
                                            ▼                       ▼
                               ┌──────── centre of the stick ────────┐
                               │ battery + protection + charger      │
                               │ ESP32-C3 (gateway): ring buf ≥15 s, │──── BLE GATT ──► Phone
                               │ battery ADC, button, BLE            │
                               └─────────────────────────────────────┘
```

**`paired` data flow:**

```
 ┌──────────── Blue end ────────────┐          ┌──────────── Red end (gateway) ────────────┐
 │ LSM6DS3 ─FIFO─► ESP32-C3 (blue)  │ ESP-NOW  │ ESP32-C3 (red)  ◄─FIFO─ LSM6DS3           │
 │  104 Hz         ring buf ≥15 s   │ ───────► │ sync master, aggregator, ring buf ≥15 s   │
 │                 timebase ◄───────┼─beacon───┤ battery ADC, BLE peripheral (GATT)        │
 └──────────────────────────────────┘          └───────────────────┬───────────────────────┘
                                                                   │ BLE notifications (+ app ACK writes)
                                                                   ▼
                                       ┌───────────── Phone (Android / iOS) ─────────────┐
                                       │ Flutter UI ◄─► bo-fusion (Rust, via frb)        │
                                       │ session storage (on device), audio cues, export │
                                       └─────────────────────────────────────────────────┘
```

- **Master (red)** is the BLE peripheral the phone connects to (decision Q6), the time-sync master, and the aggregator that forwards the follower's packets to the phone.
- **Follower (blue)** samples, converts its timestamps to the master's timebase, and sends packets to the master over ESP-NOW.
- **Risk (`paired` only):** BLE and ESP-NOW share one radio and one CPU core on the C3. Phase 1 includes a coexistence spike before the protocol is frozen ([§12](#-12-risks)). If it fails, `single` is the ready-made fallback.

In both topologies the phone sees the same protocol, and samples are tagged by **end** (`red`/`blue`), not by board. The app and CSV do not care which topology produced the data.

### 1.3 Target platforms

| Platform    | Scope                                                                                                                                                                                                                                             |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Android** | Full feature set. BLE runs in a foreground service so sessions and audio cues continue with the screen off.                                                                                                                                       |
| **iOS**     | Full feature set within iOS background limits: `bluetooth-central` and `audio` background modes.                                                                                                                                                  |
| **Web**     | **Analysis only:** import an exported CSV and view charts and the 3D replay. Live connection is not supported: Web Bluetooth only works in Chromium browsers, not at all on iOS, and has no background operation. The Rust core is built to WASM. |

## 📐 2. Canonical Orientation Frame

### 2.1 Room frame (right-handed, X forward / Y left / Z up)

The floor-zero pose defines it. **You stand in the dojo facing shomen and lay the stick on the floor in front of you: red tip towards shomen, blue tip towards you, button face up, USB-C connectors pointing to your right.**

- **+X (forward):** the stick axis from the **blue tip to the red tip**, pointing at **shomen**. In body terms, +X points from the blue end to the red end.
- **+Z (up):** the **button face and the top faces of the boards** point at the ceiling. At rest each accelerometer reads **+1 g on +Z** (the specific-force convention).
- **+Y (left):** follows from X × Y = Z. The **USB-C connectors face your right, which is −Y**.

> Two corrections from the earlier drafts:
>
> - The first draft used X forward / Y right / Z up. That frame is left-handed and would have flipped the sign of every yaw and cross product.
> - Both earlier drafts said the axis ran from **red to blue** towards shomen. With red placed towards shomen, forward actually runs **blue → red**.

### 2.2 Body frame and calibration

- The **body frame** equals the room frame when the stick is in the floor-zero pose.
- Each IMU has a constant **sensor-to-body rotation** `R_sb` (a ±90°/180° permutation matrix) that follows from how its breakout is mounted. Both are constants in `bo-proto`, and the floor-zero routine checks them (gravity must appear on body +Z for both IMUs). Lever arms in the body frame: the red IMU at **+(L/2 − 3 cm)** on X, the blue IMU at **−(L/2 − 3 cm)**, where L is the stick length.
- Full-scale ranges (planned: accelerometer ±16 g, gyroscope ±2000 dps; tune once real thrust data exists) are sent in the device-info message. The app then converts raw counts to SI units without hard-coded assumptions.

**Floor-zero acceptance checks.** Before storing the body-to-room rotation, the app verifies:

1. **Level:** for both IMUs the gravity vector is within ≤2° of body +Z. The stick lies with its **button face up**, not tilted onto a side.
2. **Still:** the gyroscope norm stays below a threshold (e.g. 1.5 °/s) and the accelerometer norm stays within ±0.05 g of 1 g for **500 ms**.
3. **Consistent:** red and blue agree on the gravity direction within ≤2°. A larger difference means an IMU is mis-mounted or `R_sb` is wrong.
4. **Pointing:** the user confirms on screen that **red points at shomen**. Accelerometers cannot sense yaw, so this cannot be verified from the data; the floor-zero defines yaw = 0.

If any check fails, the setup view shows which one failed and asks the user to reposition the stick.

### 2.3 What "the trail" means

Without absolute position, the app shows the trail as the **path of each tip** (red and blue) computed from orientation alone, **around a fixed pivot at the stick's centre**. It is a visual approximation of stick motion, not a measured trajectory. Analysis screens label it that way.

### 2.4 Thrust angle definition

The **thrust direction** is the body +X axis (blue → red, i.e. the direction the **red tip** points) rotated into the room frame. A `ThrustTarget` gives a target direction as **elevation** (degrees above the horizontal) and **azimuth** (degrees from shomen, positive to the left, i.e. towards +Y). **Deviation** is the angle between the actual and target directions on the unit sphere. This avoids the singularities that separate pitch and yaw errors would have.

## 📡 3. Wire Protocol

All message types live in the **`bo-proto`** crate (`no_std`, no allocator). They are serialised with **`postcard`** and framed with a **CRC-16**. The same crate is used by the firmware, by the host tests and, through `bo-fusion`, by the app. Every frame starts with a **protocol version byte**. The app refuses to connect to firmware with a different major version and shows an "update firmware" message.

| Message       | Direction                                                     | Content                                                                                                                                                                                                    |
| ------------- | ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DeviceInfo`  | gateway → app, on connect                                     | protocol version, firmware version, **topology** (`single` / `paired`), stick ID, gateway MAC (plus follower MAC in `paired`), IMU part per end (`WHO_AM_I`), ODR, full-scale ranges, ring-buffer capacity |
| `ImuPacket`   | gateway → app (`paired`: also follower → master over ESP-NOW) | **end** (`red`/`blue`), `seq` (u32, per end), timestamp of the first sample in the gateway's µs timebase, sync-quality flag (always `ok` in `single`), N × `[i16; 6]` raw samples at a fixed ODR           |
| `ButtonEvent` | gateway → app                                                 | `press_start` / `press_end`, timestamp in the gateway's timebase, `seq`                                                                                                                                    |
| `Battery`     | gateway → app, on connect and every 30 s                      | millivolts, estimated state of charge %, charging flag if the hardware supports it                                                                                                                         |
| `SyncBeacon`  | **`paired` only**: master → follower (ESP-NOW broadcast)      | stick ID, master µs timer, beacon counter                                                                                                                                                                  |
| `Ack`         | app → gateway (GATT write)                                    | per end: highest contiguous `seq` received (cumulative ACK)                                                                                                                                                |
| `Gap`         | gateway → app                                                 | per end: `seq` range lost to ring-buffer overflow                                                                                                                                                          |

### 3.1 Sizing

- **Sample rate: 104 Hz.** The LSM6DS3 output data rates are 12.5/26/52/104/208… Hz; it has no 100 Hz setting. The IMU FIFO is read on a watermark interrupt. Each sample's timestamp is reconstructed from the FIFO-drain time and the fixed ODR, then the IMU clock is checked against the MCU clock.
- **Packet ≈ 100 ms** (about 10 samples × 12 B = 120 B plus header). This fits the ESP-NOW 250 B payload and a BLE ATT MTU of 247 without fragmentation, and keeps live and drill latency near 100 ms. _(The earlier 1 s burst would have added up to 1 s of lag to the 20 Hz live view and to the drill cues.)_
- **Throughput:** 2 IMUs × 104 Hz × 12 B ≈ 2.5 KB/s plus overhead, in both topologies. That is well within BLE with Data Length Extension on a 2M or 1M PHY.
- **Ring buffer ≥15 s per end** (≈19 KB per end). The gateway holds both ends (≈40 KB of the C3's ~400 KB SRAM); in `paired` the follower also holds ≥15 s of its own data. The buffer must be larger than the **10 s ACK timeout** (decision Q1), so the user is warned before any data is lost.
- **`single` bus load:** each FIFO is read at 104 Hz × 12 B ≈ 1.25 KB/s (≈2.5 KB/s for both), well within 100 kHz I²C (≈10 KB/s) or ≤1 MHz SPI.

### 3.2 Reliability rules (decision Q1)

- The app sends a **cumulative ACK** roughly every 500 ms. The gateway frees buffered packets up to the ACKed `seq` and, after a reconnect, re-sends from the first unacknowledged `seq`.
- `paired`: follower → master relies on ESP-NOW's MAC-layer acknowledgement plus `seq`. The follower re-sends from its own buffer until the master has the data.
- **10 s without progress** (no new ACKed data on the app side, or in `paired` the follower's data missing at the master) → the app plays a **dedicated warning audio clip** (to be recorded later; a placeholder clip ships until then) and shows a banner. The firmware keeps sampling and buffering throughout; button presses never interrupt the sample stream.
- If the buffer still overflows, the gateway sends a `Gap` message. Gaps are stored with the session and shown in charts and the replay as hatched regions.

### 3.3 Time synchronisation

- **`single`:** both IMUs are timestamped by the same MCU clock, so no inter-board sync is needed. Each IMU's internal ODR oscillator still differs slightly from nominal, so the firmware estimates each FIFO's actual rate from the MCU clock (as in [§3.1](#31-sizing)).
- **`paired`:**
  - The master broadcasts a `SyncBeacon` every **1 s**.
  - The follower estimates **offset and skew** (linear fit over the last ~10 beacons) and maps its local timestamps into the master's timebase. Crystal drift (±10–20 ppm) adds up to tens of µs per second, so offset-only correction is not enough over a long kata.
  - The follower sets `sync-quality = degraded` if it has missed beacons for more than 5 s. The app shows a sync warning on the live screen.
  - **Target residual error < 1 ms**, an order of magnitude below the 9.6 ms sample period.

### 3.4 Button semantics

The firmware debounces (20–50 ms) and emits **only `press_start` and `press_end`**. **Click and long press are both derived in the app** from the duration between them, with thresholds in app settings (e.g. click < 600 ms ≤ long press). The previous draft had the firmware emit `click`, which contradicted "the app derives long press".

## 🎨 4. Visual Design System: Monochrome, Simple, Stick-Recognisable

| Token            | Light     | Dark      | Usage                                           |
| ---------------- | --------- | --------- | ----------------------------------------------- |
| `surface`        | `#F7F7F7` | `#121212` | App background                                  |
| `surfaceRaised`  | `#FFFFFF` | `#1E1E1E` | Cards, chart panels                             |
| `onSurface`      | `#1A1A1A` | `#EDEDED` | Primary text, primary series                    |
| `onSurfaceMuted` | `#6B6B6B` | `#A0A0A0` | Secondary labels, axes                          |
| `divider`        | `#E0E0E0` | `#2C2C2C` | Gridlines, separators (**never a data series**) |
| `stickRed`       | `#C62828` | `#EF5350` | Red-end mesh, red-end series, legend            |
| `stickBlue`      | `#1565C0` | `#42A5F5` | Blue-end mesh, blue-end series, legend          |
| `accent`         | `#1A1A1A` | `#EDEDED` | Active icons, selected ranges                   |

- The only colours are the **red and blue stick ends**, and they mean only "which end". In charts, **end identity = red/blue** and **axis identity = line style** (solid X, dashed Y, dotted Z, thick magnitude). Every series is legible against `surfaceRaised`; the earlier idea of using `divider` grey as a series colour fails contrast. Status banners (drift, link loss, low battery) use `onSurface` text with an icon, not a new colour.
- The 3D stick is a **matte neutral grey cylinder**. Its last 3 cm at each end are `stickRed` / `stickBlue`, matching the sensor offset.
- In dark mode, raised surfaces stay lighter than the background (`#1E1E1E` on `#121212`), keeping the card hierarchy.
- **3D rendering:** a `CustomPainter` with `vector_math` (perspective projection, painter's-algorithm ordering). This is enough for a cylinder, tips, axes and a polyline trail. It works on every platform including web, and it **renders in golden tests**, which a GL texture does not. `three_dart`, `flutter_gl` and `ditredi` are dropped.
- Golden tests load real fonts (e.g. a bundled Inter/Roboto via `FontLoader`), so text renders as glyphs rather than the test font's boxes.

## 🗺️ 5. Phased Implementation Plan

### Phase 0 — Repository skeleton and toolchain pinning (1–2 days)

```
bo-sensor/
├── Cargo.toml                 # host workspace: crates/*, app/rust
├── rust-toolchain.toml        # pinned stable + targets: riscv32imc-unknown-none-elf, wasm32-unknown-unknown
├── deny.toml                  # cargo-deny policy
├── crates/
│   ├── bo-proto/              # no_std: wire types, postcard framing, CRC, end (red/blue) + friendly-name constants, lever arms
│   ├── bo-fw-logic/           # no_std: debounce, ring buffer, ACK window, sync estimator, FIFO timestamping — host-testable
│   └── bo-fusion/             # std: fusion, LTTB, deviation, time-warp, drift detector, CSV import/export, zip
├── firmware/                  # separate workspace (own Cargo.lock, .cargo/config.toml target = riscv32imc); thin esp-hal binary
│                              #   features: topology-single | topology-paired-master | topology-paired-follower (exactly one)
├── app/                       # Flutter (Android, iOS, Web)
│   └── rust/                  # flutter_rust_bridge crate wrapping bo-fusion
├── .github/workflows/
└── renovate.json              # keeps SHA-pinned actions, crates and pub deps current
```

- The crate cannot be called `core`, because that clashes with Rust's built-in `core` crate. The `no_std` / `std` split above also fixes the earlier contradiction where wire types lived in a `std` crate that the firmware could not use.
- The ESP32-C3 is RISC-V, so **stable Rust with the `riscv32imc-unknown-none-elf` target** is enough. The Xtensa `esp` toolchain and `espup` are not needed. The firmware stays a separate workspace only because of its target-specific `.cargo/config.toml`.
- **Pin everything.** Commit `Cargo.lock` (both workspaces) and `pubspec.lock`. Pin Flutter in `.fvmrc` (CI reads the same version). Pin every GitHub Action to a **commit SHA**, and pin `flutter_rust_bridge_codegen` to the same version as the runtime crate. CI runs `cargo … --locked` and `flutter pub get --enforce-lockfile`.

**Done when:** an empty app builds for Android, iOS and Web; `cargo test` passes on the host; all three firmware variants build for the C3, and building with zero or two topology features fails; CI is green.

### Phase 1 — Firmware: sampling, sync, buffering, BLE (2–3 weeks)

Start with `topology-single`. It has the fewest moving parts (no ESP-NOW, no sync) and needs only one ESP. Then add the paired variants.

0. **Power bring-up (both topologies, before any firmware work).** Build the power path from [§1.1.1](#111-protection-and-passive-components). Using a current-limited bench supply, check the 3V3 rail at every board under radio transmit load (no brown-out reset), check reverse-polarity protection with a deliberately reversed connector, and confirm that USB plugged in together with the battery does not back-feed. Only then connect the battery.
1. **Long-bus spike (`single`).** With the ESP in the centre, read both IMUs over full-length ~87 cm branch cables (with the series resistors, pull-ups and decoupling from §1.1.1) at 104 Hz for 30 minutes. Count CRC/NACK errors and FIFO overruns. Choose option A (separate I²C + SPI buses, preferred), B (I²C star) or C (SPI star), and record the decision.
2. **Coexistence spike (`paired`).** Run ESP-NOW receive and a BLE GATT peripheral at the same time on the C3 at the target data rate. Stack: `esp-hal`, `esp-radio` (formerly `esp-wifi`) for ESP-NOW and the BLE controller, `trouble-host` for GATT, `embassy` for async. Measure packet loss and latency. If it is not acceptable, `single` remains the supported topology and `paired` is deferred.
3. **Topology selection:** Cargo features with a `compile_error!` guard for exactly one, plus `BO_STICK_ID` for the paired variants. Topology-specific code stays in the binary (task wiring); `bo-fw-logic` stays topology-agnostic.
4. **Sampling:** LSM6DS3 FIFO at 104 Hz (two IMUs on one ESP in `single`), raw `i16` values, no floats, `WHO_AM_I` check for DS3/TR-C.
5. **Sync (`paired`):** beacon with stick ID and an offset+skew estimator (logic in `bo-fw-logic`).
6. **Buffering and ACK window:** ≥15 s ring buffer, cumulative ACK, `Gap` reporting.
7. **Button:** debounce, `press_start`/`press_end` only.
8. **Battery:** ADC on the gateway, `Battery` message on connect and every 30 s (decision Q7).
9. **Power:** deep sleep after N minutes without a BLE connection; wake on button. In `paired`, the follower sleeps when beacons stop and wakes on a timer to listen for them.
10. **Firmware updates:** flashing over USB-C with `espflash` is enough for now; version and topology reported in `DeviceInfo`.

**Done when** (per topology):

- **Both:** a 30-minute host-logged capture shows no gaps over a stable link; a 10 s link interruption recovers without loss; button events arrive in the gateway's timebase.
- **`single`:** zero bus errors on both ~87 cm branch cables.
- **Both:** no brown-out resets during 30 minutes of continuous BLE streaming on battery power.
- **`paired`:** sync residual < 1 ms, and a second stick with a different ID nearby does not interfere.

### Phase 2 — Rust core: fusion and analysis primitives (2–3 weeks)

- **Fusion:** a rigid-body orientation estimate (complementary filter or Madgwick-style gradient filter, using both IMUs and the known lever arms). It returns `(timestamp, quaternion)` at 104 Hz. The floor-zero supplies the body-to-room rotation; session-zero resets yaw.
- **Yaw drift (decision Q2):** session-zero is the primary mitigation. A **drift detector** estimates gyro bias during still intervals and from red/blue gyro disagreement (both measure the same rigid-body rotation), accumulates the yaw uncertainty since session-zero, and raises a `DriftSuspected` event past a threshold (e.g. 5°). The app shows a **non-blocking banner that opens the reset view**. A zero-angular-rate update is optional and may be added later.
- **Deviation and cue logic:** the [§2.4](#24-thrust-angle-definition) angle, plus the cue-interval mapping.
- **Downsampling:** **LTTB** for 2D time series (it is a 1-D algorithm). For the 3D trail, use time-uniform decimation or Ramer–Douglas–Peucker in 3D. The target is at most a few thousand points per visible window.
- **CSV (decision Q10):** export and **import** with the schema in [§7](#-7-data-layer-and-export). Round-trip tested. Optional zip using the `zip` crate, so zipping also works on web.
- **WASM:** `bo-fusion` must compile to `wasm32-unknown-unknown` for the web build.

**Done when:** fusion on a synthetic rotation dataset (generated from a known quaternion trajectory) stays within ≤1° of ground truth for pitch and roll and ≤2° for yaw after 60 s; CSV round-trip is bit-exact for raw columns.

### Phase 3 — Flutter shell, bridge, BLE connection (1–2 weeks)

- `flutter_rust_bridge`. **Synchronous FFI** calls for per-packet work (parse and fuse one ~100 ms packet), async calls for session-level work (open, export, import). On web, frb's WASM mode needs cross-origin isolation headers (COOP/COEP) on the host.
- Theme from the [§4](#-4-visual-design-system-monochrome-simple-stick-recognisable) tokens (`ColorScheme.light` / `.dark`).
- **BLE client** (e.g. `flutter_blue_plus` or `flutter_reactive_ble`; choose after testing reconnection on both platforms). Runtime permissions: Android 12+ `BLUETOOTH_SCAN`/`BLUETOOTH_CONNECT` (with `neverForLocation`); iOS `NSBluetoothAlwaysUsageDescription`.
- **Connection state machine:** `disconnected → scanning → connecting → handshake (DeviceInfo, version check, topology) → connected → degraded (link stalled; in paired also: follower missing or sync lost) → reconnecting`. Every state has a UI representation. In `single`, the follower and sync states never occur and their UI is hidden. The app remembers the gateway's MAC for reconnecting and shows the **friendly names "Red end" / "Blue end" from constants** for the two ends (decision Q8).
- **Background operation:** an Android foreground service (type `connectedDevice`, with `mediaPlayback` if needed for cues) and the iOS `bluetooth-central` + `audio` background modes, so sessions, drills and warnings keep running with the screen off.
- **Battery UI:** a battery indicator in the app bar, a warning below a threshold (e.g. 15%), and a stronger warning before a session starts if the charge is unlikely to last.

**Done when:** connect, reconnect and background operation work on one Android and one iOS test phone for 30 minutes with the screen off.

### Phase 4 — Calibration, session flows, live view, audio (2 weeks)

- **Setup view (floor-zero):** "Stand facing shomen. Lay the stick flat on the floor in front of you, **button face up**, red tip towards shomen, blue tip towards you, USB-C to your right. Hold still." Runs the [§2.2](#22-body-frame-and-calibration) checks, including on-screen confirmation of the red-to-shomen direction, and stores the rotation.
- **Reset view:** the session-zero flow. Reached from the session start and from the drift banner.
- **Session start:** waits for a `click`, marks session-zero, starts recording.
- **Button routing:** `click` is used only in setup, reset and session dialogs and is ignored elsewhere. **Long press is handled globally**; see below.
- **Long press = "come back to the app" (call-back).** When someone else is using the phone, a long press on the stick should pull the phone back to bo-sensor. Platform limits:
  - **Android:** posts a high-priority notification and plays a call-back audio clip. Bringing the app to the front automatically (a full-screen intent) is restricted on Android 14+ to calling and alarm apps, so tapping the notification is the reliable path.
  - **iOS:** apps cannot bring themselves to the front. The app posts a time-sensitive notification and plays the audio clip.
  - It works only while the app is alive in the background with BLE connected. That is guaranteed during a session (foreground service / background modes), not after the OS has terminated the app.
- **Live view (battery-conscious):** fusion runs at 104 Hz in Rust; the UI samples the latest pose at **20 Hz** with exponential smoothing and draws only the stick and a short trailing polyline. Chart layout is skipped. Rendering pauses when the app is backgrounded or the screen is off; **recording, drill cues and warnings continue**.
- **Audio (decision Q5):**
  - **Cue beeps:** a low-latency synthesised tone, generated rather than played from a file. Use a soft envelope (≈10 ms attack/release), a mid frequency (≈600–900 Hz) and a user-adjustable volume, so it is less annoying. A library with waveform generation such as `flutter_soloud` is the candidate; **measure the jitter on the target phones in this phase**.
  - **Pre-recorded clips** for when the phone is not close: link/sync stalled (Q1), call-back (long press), low battery. The clips are recorded later; placeholders ship until then.

**Done when:** floor-zero rejects a tilted or moving stick, the session flow works using only the stick button, cue jitter is < 20 ms on both test phones, and long press triggers the call-back with the screen off.

### Phase 5 — Post-session analysis (3–4 weeks)

The analysis screen opens a stored or imported session, runs fusion in Rust **once**, and presents coordinated views with a shared time cursor:

- **Acceleration and angular rate vs. time:** pick X/Y/Z/magnitude for each end and overlay any subset (`fl_chart` `LineChartBarData`). Pinch-zoom and pan use `FlTransformationConfig`.
- **Range selection:** a custom draggable overlay with handles drives the visible viewport (`fl_chart` has no built-in range selector). Gaps appear as hatched regions.
- **3D replay:** a scrubbable timeline, the full downsampled tip trail ([§2.3](#23-what-the-trail-means)), and red/blue ends.
- **Derived metrics:** tip angular velocity, acceleration magnitude, deviation from the target.
- The series are prepared once per zoom level (LTTB per viewport) and held in a `ValueNotifier`, so gestures repaint only the chart.
- **Export (decision Q10):** CSV or zipped CSV through the platform share sheet.
- **Web:** this screen plus CSV import is the whole web app.

### Phase 6 — Gamification: thrust drills and kata mode (3–4 weeks)

- **Thrust drills:** `ThrustTarget { elevationDeg, azimuthDeg, marginDeg, farDeg }`. The cue scheduler evaluates deviation at 20 Hz. Deviation ≥ `farDeg` → a beep every **2 s**. Between `farDeg` and `marginDeg` the interval **shrinks linearly** to a minimum (e.g. 250 ms). **Inside `marginDeg` → silence.** Presets and margins can be edited in settings; the preset list itself is still open ([§11](#-11-remaining-open-questions)).
- **Kata mode:** record a reference session (stored on the device only, decision Q3). Then apply **piecewise-linear time warps** ("slower here, faster here"). The warped reference supplies a target pose at each moment, and the same cue scheduler fires when deviation exceeds the per-segment tolerance. Design the warp model (monotonic knot list, evaluation, editing operations) and test it in `bo-fusion` before building the UI.

## 🗄️ 6. Session Lifecycle Summary

`connect → (floor-zero if not stored) → session-zero (click) → recording [live view | drill | kata] → stop (click or UI) → stored → analysis → export`. A drift banner can interrupt **recording**, leading to reset view and back to recording; recording continues in the same session, with a re-zero marker.

## 💾 7. Data Layer and Export

- **Storage (decisions Q3, Q4):** on the device only, with one implicit user (no profiles). Each session is one append-only binary file of raw `bo-proto` frames (cheap, lossless, can be re-fused when the algorithm improves) plus a metadata row in SQLite (date, duration, mode, calibration quaternion, gaps, firmware version). Size: ≈2.5 KB/s → ≈9 MB per hour.
- **Kata references** are sessions flagged as references, with their warp model stored alongside.
- **Web:** nothing is persisted; imported files are held in memory.
- **CSV export schema v1** (RFC 4180, `.` decimal separator, UTF-8, no comment lines; the version is identified by the exact header row):

  ```
  t_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,az_mps2,gx_radps,gy_radps,gz_radps,event
  ```

  - Times are µs since session-zero in the gateway's timebase. `end` is `red`/`blue`, the same in both topologies. SI columns are in the **calibrated body frame**, so the file replays without the device. Raw columns preserve exact values for round-trip import.
  - Non-sample rows leave the IMU columns empty and set `event` to one of `session_zero`, `re_zero`, `press_start`, `press_end`, `gap_start`, `gap_end`.
  - A second file, `…_meta.json`, holds the calibration, full-scale ranges, firmware version and app version. It is included in the zip, and the plain-CSV export offers it as well.

- **Filename (decision Q10):** `bo-sensor_<session start, ISO 8601 basic format, local time with offset>.csv`, e.g. `bo-sensor_20261201T154714+0200.csv`. The basic format avoids `:`, which is invalid in Windows and some Android file names. The zip option produces `bo-sensor_20261201T154714+0200.zip` containing the CSV and the metadata file.

## 🧪 8. Testing Strategy

The most important rule is still **hardware tests never block PRs**.

### Unit tests (every push)

| Layer         | What to test                                                                                                                                                                        | Tool                                                                                                                             |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `bo-proto`    | postcard round-trip, CRC, version handling, **property tests** on malformed frames                                                                                                  | `cargo test`, `proptest`                                                                                                         |
| `bo-fw-logic` | debounce, ring-buffer wrap, cumulative ACK, gap detection, offset+skew estimator, FIFO timestamp reconstruction                                                                     | `cargo test` on the host (crate is `no_std` outside `cfg(test)`)                                                                 |
| `bo-fusion`   | fusion against a **synthetic ground-truth trajectory**, LTTB/RDP, deviation, cue-interval mapping, time warp, drift detector, CSV round-trip                                        | `cargo test`                                                                                                                     |
| Dart          | widgets, theme tokens, chart-data transforms, cue scheduler, connection state machine, click/long-press derivation, golden images of key screens (including the 3D `CustomPainter`) | `flutter test`, with the Rust bridge **mocked** behind a Dart interface so plain `flutter test` does not need the native library |

The firmware's hardware access sits behind small traits (`ImuRead`, `Clock`, `RadioSend`, `BleLink`). The real implementations bind to `esp-hal`; tests use synthetic sequences.

### Integration tests

| Boundary           | How                                                                                                                                                                                                                             | When                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Rust ↔ Dart bridge | `cargo build` the bridge crate, then `flutter test integration_test -d linux` (Linux desktop enabled **only as a test host**) under `xvfb-run`, with `RustLib.init()` in `setUpAll`                                             | PR, path-filtered to `crates/**`, `app/rust/**` and the bridge Dart files |
| Session flow       | replay a pre-recorded binary session through the real bridge: open → fuse → analysis → scrub → export → re-import                                                                                                               | same job                                                                  |
| Firmware on QEMU   | Espressif QEMU fork with ESP32-C3 support: framing, ring-buffer behaviour, and topology-specific task wiring for each of the three variants (radio is not emulated, so sync is tested with an injected `RadioSend`/`RadioRecv`) | nightly                                                                   |

### On hardware (manual or nightly self-hosted)

`embedded-test` + `probe-rs` over the C3's **built-in USB-Serial-JTAG** (no external probe needed). It tests real IMU FIFO timing, the long IMU bus (`single`), ESP-NOW beacons and BLE coexistence (`paired`), and button debounce.

### Golden discipline

Goldens are **verified** in the normal `flutter test` run. They are **regenerated only** by a manual `workflow_dispatch` workflow on the same Linux image; its output artifact is reviewed and committed. (The previous draft's PR job ran `--update-goldens`, which overwrites the reference images, so it could never fail.)

## ⚙️ 9. GitHub Actions: Minimal CI Minutes

### PR + main workflow

```yaml
name: ci
on:
  pull_request:
  push:
    branches: [main] # warms caches that PRs can restore (PR caches are not shared between PRs)
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true
permissions:
  contents: read

jobs:
  changes:
    runs-on: ubuntu-latest
    outputs:
      firmware: ${{ steps.f.outputs.firmware }}
      bridge: ${{ steps.f.outputs.bridge }}
      lock: ${{ steps.f.outputs.lock }}
    steps:
      - uses: actions/checkout@<sha>
      - id: f
        uses: dorny/paths-filter@<sha>
        with:
          filters: |
            firmware: ['firmware/**', 'crates/bo-proto/**', 'crates/bo-fw-logic/**']
            bridge:   ['crates/**', 'app/rust/**', 'app/lib/src/rust/**']
            lock:     ['**/Cargo.lock', 'deny.toml']

  rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<sha>
      - run: rustup toolchain install # reads rust-toolchain.toml
      - uses: Swatinem/rust-cache@<sha>
      - run: cargo fmt --all --check
      - run: cargo clippy --locked --workspace --all-targets -- -D warnings
      - run: cargo test --locked --workspace

  firmware:
    needs: changes
    if: needs.changes.outputs.firmware == 'true'
    runs-on: ubuntu-latest
    defaults: { run: { working-directory: firmware } }
    steps:
      - uses: actions/checkout@<sha>
      - run: rustup toolchain install
      - uses: Swatinem/rust-cache@<sha>
        with: { workspaces: firmware }
      # One job with sequential runs: dependencies compile once, and only the firmware crate rebuilds per variant (cheaper than a matrix)
      - run: |
          cargo clippy --locked --release --features topology-single -- -D warnings
          BO_STICK_ID=0 cargo clippy --locked --release --features topology-paired-master -- -D warnings
          BO_STICK_ID=0 cargo clippy --locked --release --features topology-paired-follower -- -D warnings
          if cargo check --locked --release 2>/dev/null; then echo "::error::build without a topology feature must fail"; exit 1; fi

  deny:
    needs: changes
    if: needs.changes.outputs.lock == 'true'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<sha>
      - uses: EmbarkStudios/cargo-deny-action@<sha> # pinned version = reproducible gate

  flutter:
    runs-on: ubuntu-latest
    defaults: { run: { working-directory: app } }
    steps:
      - uses: actions/checkout@<sha>
      - uses: subosito/flutter-action@<sha>
        with:
          flutter-version-file: .fvmrc
          cache: true # SDK + pub cache, keyed on version and pubspec.lock
      - run: flutter pub get --enforce-lockfile
      - run: dart format --output=none --set-exit-if-changed lib test
      - run: flutter analyze
      - run: flutter test --no-pub # unit + widget + golden *verification*, bridge mocked

  bridge:
    needs: changes
    if: needs.changes.outputs.bridge == 'true'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<sha>
      - run: rustup toolchain install
      - uses: Swatinem/rust-cache@<sha>
      - uses: subosito/flutter-action@<sha>
        with: { flutter-version-file: .fvmrc, cache: true }
      - run: cargo install flutter_rust_bridge_codegen --locked --version <pinned>
      - run: flutter_rust_bridge_codegen generate && git diff --exit-code # generated bindings up to date
        working-directory: app
      - run: sudo apt-get install -y ninja-build libgtk-3-dev xvfb
      - run: xvfb-run flutter test integration_test -d linux
        working-directory: app
```

- **Caching:** keys include the lockfile hashes (`rust-cache` and `flutter-action` handle this) and any matrix axis, with `restore-keys` fallbacks so a lockfile change does not start from nothing.
- **Budget:** with warm caches, `rust` takes 2–4 min, `flutter` 2–4 min, and `firmware`/`bridge` run only when their paths change. No macOS or Windows runners in the PR gate.
- **Renovate** updates SHA pins (with version comments), crates, pub packages and the Flutter version in `.fvmrc`.

### Nightly workflow (scheduled, non-blocking)

- QEMU ESP32-C3 firmware tests.
- `cargo deny check` across both workspaces (new advisories appear without lockfile changes).
- Android debug APK build and `flutter build web --wasm`, with the WASM build of `bo-fusion`.
- **iOS build** (`flutter build ios --no-codesign`) on a macOS runner **weekly**, not nightly, because macOS minutes cost 10× Linux minutes.
- Optional self-hosted job for `embedded-test` on real hardware.

### Manual workflows

- `update-goldens` (`workflow_dispatch`) regenerates and uploads golden images.

## 📋 10. Decisions Log

| #   | Topic                  | Decision                                                                                                                                                                                                                                                                                                                      | Applied in                   |
| --- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| Q1  | ACK protocol           | **10 s** without acknowledged progress → dedicated warning audio clip (recorded later; placeholder until then) plus banner. Cumulative ACK, ≥15 s ring buffer, `Gap` reporting.                                                                                                                                               | §3.1, §3.2, Phase 1, Phase 4 |
| Q2  | Yaw drift              | **Session-zero before each session is enough.** The app detects suspected drift and shows a non-blocking banner that opens the reset view. Zero-angular-rate update is optional.                                                                                                                                              | §2, Phase 2, Phase 4         |
| Q3  | Kata reference storage | **On the device only.**                                                                                                                                                                                                                                                                                                       | §7, Phase 6                  |
| Q4  | Users                  | **Single user**, no login or profiles.                                                                                                                                                                                                                                                                                        | §0, §7                       |
| Q5  | Audio                  | **Low-latency synthesised soft beep** for cues; **pre-recorded clips** for messages when the phone is away (so far: link/sync warning, call-back, low battery).                                                                                                                                                               | Phase 4                      |
| Q6  | Phone link             | **Phone ↔ gateway over BLE.** In `paired` the follower reaches the master over ESP-NOW.                                                                                                                                                                                                                                       | §1.2, §3                     |
| Q7  | Battery                | **Yes.** Telemetry on connect and every 30 s; one shared battery measured by the gateway.                                                                                                                                                                                                                                     | §1.1, §3, Phase 1, Phase 3   |
| Q8  | End identity           | **Friendly names "Red end" / "Blue end" from constants** in `bo-proto`. Data is tagged by end, not board; firmware roles come from the build-time topology, not a MAC table.                                                                                                                                                  | §1.2, Phase 3                |
| Q9  | Haptics                | **None.**                                                                                                                                                                                                                                                                                                                     | §0 non-goals                 |
| Q10 | Export                 | **CSV**, filename `bo-sensor_<ISO 8601 date-time>.csv`, optional **zip**. CSV also importable (web viewer).                                                                                                                                                                                                                   | §7, Phase 5                  |
| D1  | Frame                  | X forward / Y left / Z up (right-handed). Floor-zero: standing facing shomen, stick in front, **red towards shomen, blue towards the user**, button up, USB-C to the user's right → +X = blue→red, USB-C faces −Y.                                                                                                            | §2                           |
| D2  | Hardware               | ESP32-C3 + GY-LSM6DS3 (DS3 or DS3TR-C), 104 Hz.                                                                                                                                                                                                                                                                               | §1, §3                       |
| D3  | Platforms              | Android, iOS; Web as CSV viewer with known connectivity limits.                                                                                                                                                                                                                                                               | §1.3                         |
| D4  | Long press             | Global "call the phone back" (notification plus audio clip; platform limits apply).                                                                                                                                                                                                                                           | Phase 4                      |
| D5  | 3D                     | `CustomPainter` + `vector_math`.                                                                                                                                                                                                                                                                                              | §4                           |
| D6  | Topology               | **Build-time Cargo feature:** `topology-single` (one ESP in the centre next to the battery, two IMUs at the tips), `topology-paired-master` or `topology-paired-follower` (exactly one). Paired builds also take `BO_STICK_ID`. Master = red end = gateway. `single` is built first and is the fallback if coexistence fails. | §1.2, Phase 1, §9            |
| D7  | Electrical protection  | Protected 1S cell, protected charger, switch, PTC fuse, reverse-polarity MOSFET, OR-ing diode to each board's 5V pin, bulk and decoupling capacitors, pull-ups, series resistors, ESD arrays, keyed connectors. IMUs on 3V3 only.                                                                                             | §1.1.1, Phase 1              |

## ❓ 11. Remaining Open Questions

| #   | Question                                                                                                                                                                                                                     | Needed before                     |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| O1  | `paired`: is the button wired to the master (assumed)? Does the power wiring along the stick also carry the button line?                                                                                                     | Phase 1                           |
| O2  | IMU bus (I²C or SPI, decided by the long-bus spike in `single`), pin mapping, and the mounting orientation of each breakout (defines `R_sb`)                                                                                 | Phase 1                           |
| O2b | Exact ESP and IMU module part numbers bought. Their schematics decide which §1.1.1 parts are already on board (LDO rating, pull-ups, USB ESD, VBUS diode).                                                                   | Before ordering parts             |
| O3  | Battery chemistry (1S Li-ion/LiPo assumed) and capacity, cell with or without built-in protection, target runtime per charge. Also: in `paired`, is the battery also in the centre (assumed), with power wires to both ends? | Phase 1                           |
| O4  | Stick length (for the 3D model and the tip-trail radius)                                                                                                                                                                     | Phase 4                           |
| O5  | The preset thrust targets (elevation/azimuth list) and default margins                                                                                                                                                       | Phase 6                           |
| O6  | Script and recording of the audio clips (link warning, call-back, low battery, possibly others)                                                                                                                              | Phase 4 (placeholders until then) |
| O7  | Minimum Android/iOS versions and the physical test phones used for latency measurement                                                                                                                                       | Phase 3                           |
| O8  | iOS distribution (Apple Developer account, TestFlight) and web hosting with COOP/COEP headers                                                                                                                                | Phase 3                           |

## ⚠️ 12. Risks

| Risk                                                                         | Impact                                                                 | Mitigation                                                                                                                                                            |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BLE + ESP-NOW coexistence on a single-core C3 (`paired`)                     | Packet loss, latency                                                   | Spike in Phase 1; fallback: `topology-single`                                                                                                                         |
| Long IMU cables (2 × ~87 cm from the centre) in `single`                     | Bus errors, corrupted samples                                          | Spike in Phase 1; separate buses per IMU (option A), 100 kHz I²C with 2.2 kΩ pull-ups, series damping resistors, twisted pairs; CRC/NACK counters reported to the app |
| Electrical damage (short, reversed connector, USB back-feed, ESD, brown-out) | Destroyed boards or battery hazard                                     | §1.1.1 protection parts; bench-supply bring-up before the battery is connected                                                                                        |
| Two sticks in one dojo (`paired`)                                            | Follower syncs to the wrong master                                     | Build-time `BO_STICK_ID` in beacons and packets                                                                                                                       |
| LSM6DS3 is NRND; module variants differ                                      | Supply, driver differences                                             | Support DS3 and DS3TR-C via `WHO_AM_I`; keep the driver behind `ImuRead`                                                                                              |
| Mobile OS background limits                                                  | Lost data or cues with the screen off; long-press call-back unreliable | Foreground service and background modes; test early on real phones; document the limits                                                                               |
| Audio jitter on some phones                                                  | Drill cues feel imprecise                                              | Synthesised tone; measure in Phase 4; adjustable lookahead                                                                                                            |
| Yaw drift during long kata                                                   | Kata comparison inaccurate                                             | Session-zero, drift detector and banner; optional ZARU later                                                                                                          |
| `fl_chart` performance with dense series                                     | Janky zoom                                                             | LTTB per viewport, `ValueNotifier` isolation                                                                                                                          |

## 🔗 13. References

- ESP-NOW (ESP32-C3): https://docs.espressif.com/projects/esp-idf/en/latest/esp32c3/api-reference/network/esp_now.html
- `esp-hal` / `esp-radio`: https://github.com/esp-rs/esp-hal
- TrouBLE BLE host: https://github.com/embassy-rs/trouble
- LSM6DS3 product page and datasheet (ODR table, FIFO): https://www.st.com/en/mems-and-sensors/lsm6ds3.html
- `embedded-test`: https://github.com/probe-rs/embedded-test
- Espressif QEMU fork: https://github.com/espressif/qemu
- `flutter_rust_bridge` (including the testing and web/WASM docs): https://github.com/fzyzcjy/flutter_rust_bridge
- `fl_chart` (`FlTransformationConfig`): https://github.com/imaNNeo/fl_chart
- `flutter_soloud`: https://github.com/alnitak/flutter_soloud
- Web Bluetooth browser support: https://developer.chrome.com/docs/capabilities/bluetooth
- Flutter golden tests (`matchesGoldenFile`): https://api.flutter.dev/flutter/flutter_test/matchesGoldenFile.html
- LTTB, Steinarsson (2013): https://skemman.is/handle/1946/15343
- GitHub Actions dependency caching: https://docs.github.com/en/actions/writing-workflows/choosing-what-your-workflow-does/caching-dependencies-to-speed-up-workflows
- GitHub Actions security hardening (SHA pinning): https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions
- `cargo-deny`: https://github.com/EmbarkStudios/cargo-deny
- `subosito/flutter-action`: https://github.com/subosito/flutter-action
- `Swatinem/rust-cache`: https://github.com/Swatinem/rust-cache
