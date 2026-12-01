# Shirotaru — ESP32 Bo Stick Sensor and Flutter App: Implementation Specification

## 🧭 0. Overview

**Shirotaru** measures the motion of a bo (a 6-shaku wooden staff: **182 cm long, 30 mm in diameter**) with two IMU sensors, one at each end. The sensors are read either by **one ESP32-C3 wired to both IMUs** or by **two paired ESP32-C3 boards**, one per end. The variant is chosen at firmware build time ([§1.2](#12-topologies-build-time-setting)). A phone app records sessions, replays them in 2D charts and 3D, and runs audio-cued training drills: thrust-angle drills and kata comparison.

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

| Item                         | `single`                                                                                                                                         | `paired`                                                                             | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ESP32-C3 module/board        | 1                                                                                                                                                | 2                                                                                    | Single-core RISC-V, BLE 5 + Wi-Fi (ESP-NOW). Built-in USB-Serial-JTAG, so `probe-rs` works without an external probe. `single`: mounted **75 cm from the blue tip**, close to the button and the battery. `paired`: one at each end. In both topologies the board's **USB-C faces right** (−Y in the floor-zero pose, [§2.1](#21-room-frame-right-handed-x-forward--y-left--z-up)). The board must provide the pins in [§1.1.2](#112-pin-requirements).        |
| GY-LSM6DS3 IMU breakout      | 2                                                                                                                                                | 2                                                                                    | Bought separately from the ESP boards. Mounted **3 cm from each tip** in both topologies, mirrored ([§2.2](#22-body-frame-and-calibration)). 6-DoF accelerometer + gyroscope with on-chip FIFO. Many "GY-LSM6DS3" boards carry the **LSM6DS3TR-C**; firmware must check `WHO_AM_I` (`0x69` = LSM6DS3, `0x6A` = LSM6DS3TR-C) and support both. The original LSM6DS3 is marked NRND by ST.                                                                       |
| Push button                  | 1                                                                                                                                                | 1                                                                                    | In a **small recessed hole 80 cm from the blue tip**, at the same spot in both topologies, so it is hard to press by accident; the app also ignores stray presses ([§3.4](#34-button-semantics)). Connected to a gateway GPIO through a series resistor ([§1.1.1](#111-protection-and-passive-components)). `single`: a ~5 cm wire to the ESP at 75 cm. `paired`: wired to the **master**; the button line runs ~1 m to the red end alongside the power wires. |
| Battery                      | 1                                                                                                                                                | 1                                                                                    | **One shared 1S Li-ion/LiPo cell with built-in protection**, close to the centre of the stick, with **thick power wires** to the ESP board(s) for low voltage drop. The gateway measures its voltage through a resistor divider. Capacity and runtime do not affect the software.                                                                                                                                                                              |
| Wiring along the stick       | IMU branches from the ESP at 75 cm: ~72 cm to the blue IMU and ~104 cm to the red IMU (3V3 + GND + bus); short power and button wires to the ESP | thick power wires from the battery to each end board; ~1 m button line to the master | `single`: each IMU's data bus runs from the ESP to its tip (see the bus note below). `paired`: data between the boards goes over ESP-NOW.                                                                                                                                                                                                                                                                                                                      |
| Protection and passive parts | see [§1.1.1](#111-protection-and-passive-components)                                                                                             | see [§1.1.1](#111-protection-and-passive-components)                                 | Needed so the battery, the radio's current peaks and the long cables cannot damage the boards.                                                                                                                                                                                                                                                                                                                                                                 |

**`single` bus wiring.** The ESP sits 75 cm from the blue tip and the IMUs 3 cm from each tip, so the **blue branch is ~72 cm** and the **red branch ~104 cm**, in opposite directions. The C3 has **one** general-purpose I²C controller and **one** general-purpose SPI controller. Options, decided by the Phase 1 spike:

- **A. Separate buses (preferred):** red IMU on I²C, blue IMU on SPI, or the other way round. Each bus is a short point-to-point link with no star branch, the IMU addresses don't matter, and a fault on one cable cannot take down the other sensor. The cost is two driver paths in firmware, both behind the same `ImuRead` trait.
- **B. One I²C bus in a star:** the two IMUs use different addresses (`SA0` low = `0x6A`, high = `0x6B`). Run at 100 kHz with 2.2 kΩ pull-ups at the ESP and twisted pairs (SDA+GND, SCL+GND). The two branches add up to ~176 cm of bus capacitance, which is close to the I²C 400 pF limit, so this is the riskier option.
- **C. One SPI bus in a star:** shared SCK/MOSI/MISO with two chip-select pins, ≤1 MHz.
- Phase 1 prototypes the chosen option on full-length cables before committing.

The pins each option needs, and which can be left out, are in [§1.1.2](#112-pin-requirements).

The sensors sit **3 cm from each tip**. These lever arms are compile-time constants in `shirotaru-proto`, and the 3D mesh colours the same 3 cm. The ESP's position does not affect the fusion; only the IMU positions matter.

#### 1.1.1 Protection and passive components

These are starting values. Before ordering, check them against the **schematics of the actual modules bought**: many ESP32-C3 boards already have an LDO, an input capacitor and USB ESD protection, and many GY-LSM6DS3 boards already have an LDO and 4.7–10 kΩ I²C pull-ups. The battery is a **1S Li-ion/LiPo cell with built-in protection** (3.0–4.2 V), close to the centre of the stick.

| Part                           | Qty `single`          | Qty `paired`   | Value / example                                                                          | Where                                                                 | Why                                                                                                                                                                                                                                                                  |
| ------------------------------ | --------------------- | -------------- | ---------------------------------------------------------------------------------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Protected cell                 | 1                     | 1              | 1S cell with built-in protection (PCM)                                                   | At the battery                                                        | Stops over-discharge, overcharge and short-circuit. An unprotected Li-ion cell must never be used.                                                                                                                                                                   |
| Charger with USB-C             | 1                     | 1              | TP4056 module _with_ protection (6-pin variant), charge current set to ≤0.5C of the cell | Centre, at the battery                                                | Safe CC/CV charging. A TP4056 is not a power-path charger: either switch the load off while charging, or use a power-path charger (e.g. MCP73871).                                                                                                                   |
| Power switch                   | 1                     | 1              | Slide switch rated ≥1 A                                                                  | After the protection board                                            | Turns the stick fully off for storage and transport.                                                                                                                                                                                                                 |
| Resettable fuse (PTC)          | 1                     | 1              | ~500–750 mA hold current                                                                 | Battery + output, after the switch                                    | Limits current if a long cable is crushed or shorted.                                                                                                                                                                                                                |
| Reverse-polarity protection    | 1                     | 1              | P-MOSFET (e.g. AO3401) with a 100 kΩ gate-to-source resistor, or an ideal-diode IC       | After the fuse                                                        | A reversed connector cannot destroy the regulator or ESP.                                                                                                                                                                                                            |
| Battery/USB OR-ing diode       | 1                     | 2              | Ideal diode (e.g. LM66100) or low-Vf Schottky (e.g. SS14)                                | Between the battery line and each ESP board's 5V/VBUS pin             | **Never connect the battery straight to a dev board's 5V pin**: with USB plugged in, USB 5 V would back-feed into the battery (and the battery into the computer). The diode lets USB and battery share the board's LDO safely.                                      |
| 3.3 V regulator                | 0–1                   | 0–2            | Use the ESP board's own LDO if it is rated ≥500 mA; otherwise an AP2112K-3.3 (600 mA)    | Per ESP                                                               | Radio transmit peaks reach ~350 mA. Weak LDOs (e.g. HT7333, 250 mA) cause brown-outs.                                                                                                                                                                                |
| Bulk capacitor, ESP 3V3        | 1                     | 2              | 100 µF low-ESR (≥10 V) + 10 µF ceramic                                                   | Close to the ESP module's 3V3/GND                                     | Supplies the radio's current peaks; prevents brown-out resets.                                                                                                                                                                                                       |
| Regulator input capacitor      | 1                     | 2              | 10 µF ceramic                                                                            | At the LDO input                                                      | Keeps the LDO stable, especially with long supply wires (`paired`).                                                                                                                                                                                                  |
| IMU decoupling                 | 2                     | 2              | 100 nF ceramic at VDD and at VDDIO + 10 µF ceramic                                       | On or right next to each IMU breakout                                 | Each IMU is at the end of a long wire; local charge prevents supply dips and noise in the readings.                                                                                                                                                                  |
| I²C pull-ups (if I²C is used)  | 2 per bus             | 2              | 2.2 kΩ to 3V3                                                                            | At the ESP end of the bus                                             | Strong enough for long-cable capacitance. Account for module pull-ups in parallel and keep the total ≥1.5 kΩ (≤3 mA sink current).                                                                                                                                   |
| Series damping resistors       | 1 per bus line        | 1 per bus line | 33–100 Ω                                                                                 | At the driving end: SCL/SCK/MOSI/CS at the ESP, MISO at the IMU       | Damps ringing and reflections on the 72–104 cm cables and limits current if a line is shorted.                                                                                                                                                                       |
| ESD protection on cable lines  | 1 array per cable end | as needed      | Low-capacitance TVS array (e.g. PESD5V0S2BT, TPD4E05U06)                                 | Where each cable meets a board                                        | The stick is handled and struck; long exposed wires collect ESD that can kill GPIOs.                                                                                                                                                                                 |
| Button resistors and capacitor | 1 set                 | 1 set          | 10 kΩ pull-up to 3V3, 1 kΩ series to the GPIO, optional 100 nF to GND                    | Near the ESP (in `paired`: at the master end of the ~1 m button line) | The series resistor protects the GPIO against ESD on the button wire; in `paired` the long button line also gets a TVS (see ESD row). Firmware still debounces. The button pin must also be a deep-sleep wake source ([§1.1.2](#112-pin-requirements)).              |
| Battery voltage divider        | 1                     | 1              | 2 × 100 kΩ 1% + 100 nF ceramic at the ADC pin                                            | Gateway; ADC1 pin (GPIO0–4)                                           | Scales 4.2 V to ~2.1 V, within the ADC's range. The capacitor gives the ADC sample-and-hold a low source impedance. Draws ~21 µA all the time; optionally switch it with a P-MOSFET to save power in deep sleep. ADC2 cannot be used reliably while the radio is on. |
| Keyed connectors               | per cable end         | per cable end  | JST-PH (power) / JST-SH (signals), polarised                                             | All inter-board cables                                                | Prevents plugging a cable in backwards or into the wrong socket. Add strain relief, because the stick vibrates and gets struck.                                                                                                                                      |
| Wire                           | —                     | —              | Power: **0.35–0.5 mm²**; signals 0.05–0.08 mm², twisted with GND                         | Along the stick                                                       | Thick power wires keep the drop small at ~350 mA peaks: over a ~1 m run (2 m round trip) 0.35 mm² drops ≈34 mV, 0.14 mm² ≈86 mV. Twisting reduces crosstalk and noise pickup.                                                                                        |

**Rules:**

- Power the IMUs **only from 3V3**, never from raw battery voltage. The LSM6DS3 VDD absolute maximum is 4.8 V, and its I/O lines must not exceed VDDIO + 0.3 V.
- No 5 V logic anywhere.
- Before the first power-up, measure every rail with a multimeter, using a current-limited bench supply (e.g. 3.7 V, 300 mA limit) instead of the battery.

#### 1.1.2 Pin requirements

The ESP board is chosen to meet these requirements. **Full** means every feature in this plan works.

| Signal                               | Kind of pin                                                                                         | `single`  | `paired` master | `paired` follower | Can be left out?                                            |
| ------------------------------------ | --------------------------------------------------------------------------------------------------- | --------- | --------------- | ----------------- | ----------------------------------------------------------- |
| I²C SDA, SCL (IMU bus 1)             | Any free GPIO (the GPIO matrix routes the I²C controller to any pin)                                | 2         | 2               | 2                 | No                                                          |
| 3-wire SPI SCK, SDIO, CS (IMU bus 2) | Any free GPIO (SPI2 via the GPIO matrix). The LSM6DS3 supports 3-wire SPI, saving the MISO pin      | 3         | —               | —                 | **3rd:** both IMUs share the I²C bus (option B)             |
| Button                               | **GPIO0, 1, 3, 4 or 5**: only GPIO0–5 can wake the C3 from deep sleep, and GPIO2 is a strapping pin | 1         | 1               | —                 | No: the session flow and wake-up depend on it               |
| Battery voltage                      | **ADC1: GPIO0–4** (ADC2 is unreliable while the radio is on)                                        | 1         | 1               | —                 | **1st:** battery shown as unknown, low-battery warnings off |
| IMU INT1 wake (follower only)        | **GPIO0, 1, 3, 4 or 5** (deep-sleep wake source)                                                    | —         | —               | 1                 | **2nd:** the follower wakes on a timer instead              |
| **Total: full / minimum**            |                                                                                                     | **7 / 3** | **4 / 3**       | **3 / 2**         |                                                             |

- **So the board must expose:** `single`: at least 7 usable GPIOs, of which 2 are in GPIO0–5 (not GPIO2), one of them ADC1-capable. `paired`: master 4 GPIOs (2 in GPIO0–5), follower 3 GPIOs (1 in GPIO0–5).
- **Drop order** when a board has fewer pins: (1) battery voltage; (2) follower INT1 wake; (3) the second IMU bus in `single`. The I²C bus and the button are always needed.
- **What each drop costs:**
  - **Battery voltage:** `Battery` reports `unknown`; the battery indicator, the low-battery clip and the pre-session warning are hidden. `DeviceInfo` lists which optional pins are fitted.
  - **Follower INT1:** the follower wakes every ~2 s to listen for beacons, so it joins a few seconds later and uses more power while asleep.
  - **Second bus:** no feature is lost, but both IMUs share one long I²C star (option B), the riskiest bus option ([§1.1](#11-bill-of-materials-per-stick)).
- **IMU interrupt lines for the FIFO are not needed:** the firmware polls each FIFO every ~50 ms (the FIFO holds several seconds at 104 Hz).
- **Never use:** GPIO18/19 (USB-Serial-JTAG, needed for flashing and `probe-rs`) and GPIO12–17 (SPI flash on most modules). Strapping pins GPIO2, GPIO8 and GPIO9 must not be driven low at boot: never use them for the button or INT; GPIO8/9 are fine for I²C because the pull-ups hold them high.
- Board pin labels (D0, A0, …) differ between boards; map them to GPIO numbers from the pinout of the board actually bought.

### 1.2 Topologies (build-time setting)

The firmware is **one crate built in three variants**. Each variant is selected by exactly one Cargo feature; a `compile_error!` guard rejects zero or several:

| Feature                    | ESPs | Board role                                                                                                                   | Radio use                         | Clock sync                   |
| -------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------- | --------------------------------- | ---------------------------- |
| `topology-single`          | 1    | Gateway. Reads both IMUs (red-end IMU and blue-end IMU, told apart by bus address or CS pin, which are build-time constants) | BLE only                          | None needed: one MCU clock   |
| `topology-paired-master`   | 2    | Red end: gateway, sync master, aggregator, reads its own IMU                                                                 | BLE + ESP-NOW                     | Sends sync beacons           |
| `topology-paired-follower` | 2    | Blue end: reads its own IMU and forwards packets to the master                                                               | ESP-NOW only (no BLE advertising) | Follows the master's beacons |

- **Stick ID (`paired` only).** The paired variants also need a build-time stick ID. Set `SHIROTARU_STICK_ID` in the environment or in `.cargo/config.toml` `[env]`; read it with `env!` in the paired variants, where it is required, and with `option_env!` (default `0`) in `single`, where it only names the device. Beacons and packets carry this ID. A follower accepts only the master with the same ID, so two sticks in one dojo never cross-pair. The follower learns the master's MAC from the first matching beacon, so no MAC needs to be hard-coded. The BLE advertising name includes the ID (e.g. `shirotaru-7`), so the phone can tell sticks apart in either topology.
- **Fixed convention: master = red end.** This keeps the frame, the 3D legend and the CSV `end` column the same in both topologies without another setting.
- The firmware reports its topology in `DeviceInfo`. The app adapts: in `single` it hides sync-quality indicators and never waits for a second board.
- Build examples: `cargo build --release --features topology-single` and `SHIROTARU_STICK_ID=7 cargo build --release --features topology-paired-master`.

**`single` data flow:**

```
 Red-end IMU (3 cm from tip) ◄══ ~104 cm bus ══╗          ╔══ ~72 cm bus ══► Blue-end IMU (3 cm from tip)
                                               ▼          ▼
                               ┌────── 75 cm from the blue tip ──────┐
                               │ ESP32-C3 (gateway): ring buf ≥15 s, │──── BLE GATT ──► Phone
                               │ battery ADC, BLE; USB-C faces right │
                               │ button at 80 cm (~5 cm wire)        │
                               │ battery near the centre (91 cm)     │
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
                                       │ Flutter UI ◄─► shirotaru-fusion (Rust, via frb)        │
                                       │ session storage (on device), audio cues, export │
                                       └─────────────────────────────────────────────────┘
```

- **Master (red)** is the BLE peripheral the phone connects to (decision Q6), the time-sync master, and the aggregator that forwards the follower's packets to the phone.
- **Follower (blue)** samples, converts its timestamps to the master's timebase, and sends packets to the master over ESP-NOW.
- **Battery and button** are not drawn above: the battery sits near the centre with thick power wires to both end boards; the button (80 cm from the blue tip) has a ~1 m line to the master.
- **Risk (`paired` only):** BLE and ESP-NOW share one radio and one CPU core on the C3. Phase 1 includes a coexistence spike before the protocol is frozen ([§13](#-13-risks)). If it fails, `single` is the ready-made fallback.

In both topologies the phone sees the same protocol, and samples are tagged by **end** (`red`/`blue`), not by board. The app and CSV do not care which topology produced the data.

### 1.3 Target platforms

| Platform    | Scope                                                                                                                                                                                                                                             |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Android** | Full feature set. **Minimum Android 13 (API 33).** BLE runs in a foreground service so sessions and audio cues continue with the screen off.                                                                                                      |
| **iOS**     | Full feature set within iOS background limits: `bluetooth-central` and `audio` background modes. **Minimum iOS 26.**                                                                                                                              |
| **Devices** | No specific test devices are fixed; physical phones are available at testing time. The app must work on any phone that runs a supported OS version and gives Flutter Bluetooth LE access.                                                         |
| **Web**     | **Analysis only:** import an exported CSV and view charts and the 3D replay. Live connection is not supported: Web Bluetooth only works in Chromium browsers, not at all on iOS, and has no background operation. The Rust core is built to WASM. |

## 📐 2. Canonical Orientation Frame

### 2.1 Room frame (right-handed, X forward / Y left / Z up)

The floor-zero pose defines it. **You stand in the dojo facing shomen and lay the stick on the floor in front of you: red tip towards shomen, blue tip towards you, button face up, USB-C connectors pointing to your right.**

- **+X (forward):** the stick axis from the **blue tip to the red tip**, pointing at **shomen**. In body terms, +X points from the blue end to the red end.
- **+Z (up):** the **button face (the side with the button hole) and the top faces of the boards** point at the ceiling. At rest each accelerometer reads **+1 g on +Z** (the specific-force convention).
- **+Y (left):** follows from X × Y = Z. The **USB-C connectors face your right, which is −Y**.

> Two corrections from the earlier drafts:
>
> - The first draft used X forward / Y right / Z up. That frame is left-handed and would have flipped the sign of every yaw and cross product.
> - Both earlier drafts said the axis ran from **red to blue** towards shomen. With red placed towards shomen, forward actually runs **blue → red**.

### 2.2 Body frame and calibration

- The **body frame** equals the room frame when the stick is in the floor-zero pose.
- Each IMU has a constant **sensor-to-body rotation** `R_sb` (a ±90°/180° permutation matrix) that follows from how its breakout is mounted. Both are constants in `shirotaru-proto`, and the floor-zero routine checks them (gravity must appear on body +Z for both IMUs). Lever arms in the body frame: the red IMU at **+(L/2 − 3 cm)** on X, the blue IMU at **−(L/2 − 3 cm)**, where L = 182 cm, i.e. **±88 cm**.
- **IMU mounting (chosen; adjust when the hardware exists):** both breakouts lie **component side up** (sensor +Z = body +Z), with the sensor's printed **+X arrow pointing out towards its own tip**. The two IMUs therefore **mirror each other**: the red IMU's +Y points left (+Y), the blue IMU's +Y points right (−Y).
  - Red: `R_sb` = identity.
  - Blue: `R_sb` = 180° about Z, i.e. `diag(−1, −1, +1)`.
- The ESP boards are mounted with USB-C facing right (−Y); their orientation does not affect the fusion.
- Full-scale ranges (planned: accelerometer ±16 g, gyroscope ±2000 dps; tune once real thrust data exists) are sent in the device-info message. The app then converts raw counts to SI units without hard-coded assumptions.

**Floor-zero acceptance checks.** Before storing the body-to-room rotation, the app verifies:

1. **Level:** for both IMUs the gravity vector is within ≤2° of body +Z. The stick lies with its **button face up**, not tilted onto a side.
2. **Still:** the gyroscope norm stays below a threshold (e.g. 1.5 °/s) and the accelerometer norm stays within ±0.05 g of 1 g for **500 ms**.
3. **Consistent:** red and blue agree on the gravity direction within ≤2°. A larger difference means an IMU is mis-mounted or `R_sb` is wrong.
4. **Pointing:** the user confirms on screen that **red points at shomen**. Accelerometers cannot sense yaw, so this cannot be verified from the data; the floor-zero defines yaw = 0.

If any check fails, the setup view shows which one failed and asks the user to reposition the stick.

### 2.3 What "the trail" means

Without absolute position, the app shows the trail as the **path of each tip** (red and blue) computed from orientation alone, **around a fixed pivot at the stick's centre** (tip radius 91 cm). It is a visual approximation of stick motion, not a measured trajectory. Analysis screens label it that way.

### 2.4 Thrust angle, per-plane error and accuracy

The **thrust direction** is the body +X axis (blue → red, i.e. the direction the **red tip** points) rotated into the room frame. A target gives the direction as **elevation** (degrees above the horizontal) and **azimuth** (degrees from shomen, positive to the left, i.e. towards +Y), plus an optional **roll** (twist about the stick axis).

**Per-plane error.** The error rotation `q_err = q_target⁻¹ ⊗ q_actual` is converted to a rotation vector in the target frame. Its three components are the errors in the three planes:

| Plane | Rotation about | Meaning                   | Thrust drills                     | Kata mode |
| ----- | -------------- | ------------------------- | --------------------------------- | --------- |
| XY    | Z              | left/right (azimuth)      | used                              | used      |
| XZ    | Y              | up/down (elevation)       | used                              | used      |
| YZ    | X              | twist of the stick (roll) | ignored unless the target sets it | used      |

Measured this way there is no gimbal-lock singularity, even for vertical thrusts.

**Margin and accuracy.** One shared function in `shirotaru-fusion` turns a margin percentage into an angle:

```
REFERENCE_DEG = 45                          // 100 % margin, per plane
margin_deg(margin_pct) = REFERENCE_DEG × margin_pct / 100     // margin_pct clamped to 1–100
accuracy_pct = 100 − margin_pct
```

- **Default margin: 50 %** of 45°, i.e. **22.5° per plane**.
- As the user improves, the **margin percentage is lowered** (e.g. 50 → 40 → 30 → 20 %), which narrows the allowed error.
- The UI shows it the other way round, as **accuracy**: a 20 % margin (9°) is shown as "accuracy 80 %".
- **On target** means every used plane is within `margin_deg`.

## 📡 3. Wire Protocol

All message types live in the **`shirotaru-proto`** crate (`no_std`, no allocator). They are serialised with **`postcard`** and framed with a **CRC-16**. The same crate is used by the firmware, by the host tests and, through `shirotaru-fusion`, by the app. Every frame starts with a **protocol version byte**. The app refuses to connect to firmware with a different major version and shows an "update firmware" message.

| Message       | Direction                                                     | Content                                                                                                                                                                                                                                                         |
| ------------- | ------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DeviceInfo`  | gateway → app, on connect                                     | protocol version, firmware version, **topology** (`single` / `paired`), fitted optional pins (battery sense, follower wake), stick ID, gateway MAC (plus follower MAC in `paired`), IMU part per end (`WHO_AM_I`), ODR, full-scale ranges, ring-buffer capacity |
| `ImuPacket`   | gateway → app (`paired`: also follower → master over ESP-NOW) | **end** (`red`/`blue`), `seq` (u32, per end), timestamp of the first sample in the gateway's µs timebase, sync-quality flag (always `ok` in `single`), N × `[i16; 6]` raw samples at a fixed ODR                                                                |
| `ButtonEvent` | gateway → app                                                 | `press_start` / `press_end`, timestamp in the gateway's timebase, `seq`                                                                                                                                                                                         |
| `Battery`     | gateway → app, on connect and every 30 s                      | millivolts and estimated state of charge %, or `unknown` when the battery pin is left out; charging flag if the hardware supports it                                                                                                                            |
| `SyncBeacon`  | **`paired` only**: master → follower (ESP-NOW broadcast)      | stick ID, master µs timer, beacon counter, sleep flag                                                                                                                                                                                                           |
| `Ack`         | app → gateway (GATT write)                                    | per end: highest contiguous `seq` received (cumulative ACK)                                                                                                                                                                                                     |
| `PowerNotice` | gateway → app, just before deep sleep                         | reason (`no_motion`), so the app ends the session cleanly instead of raising a link-lost warning                                                                                                                                                                |
| `Gap`         | gateway → app                                                 | per end: `seq` range lost to ring-buffer overflow                                                                                                                                                                                                               |

### 3.1 Sizing

- **Sample rate: 104 Hz.** The LSM6DS3 output data rates are 12.5/26/52/104/208… Hz; it has no 100 Hz setting. Each IMU FIFO is polled every ~50 ms, so no interrupt pins are needed. Each sample's timestamp is reconstructed from the FIFO-drain time and the fixed ODR, then the IMU clock is checked against the MCU clock.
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

**Accidental presses.** The button sits in a small recessed hole, so it is hard to press by accident. The app also ignores stray presses by definition: firmware drops bounces shorter than the debounce time, a click outside the setup, reset and session dialogs does nothing, and only a long press acts everywhere.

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
- The 3D stick is a **matte neutral grey cylinder, to scale (182 cm × 30 mm)**. Its last 3 cm at each end are `stickRed` / `stickBlue`, matching the sensor offset.
- In dark mode, raised surfaces stay lighter than the background (`#1E1E1E` on `#121212`), keeping the card hierarchy.
- **3D rendering:** a `CustomPainter` with `vector_math` (perspective projection, painter's-algorithm ordering). This is enough for a cylinder, tips, axes and a polyline trail. It works on every platform including web, and it **renders in golden tests**, which a GL texture does not. `three_dart`, `flutter_gl` and `ditredi` are dropped.
- Golden tests load real fonts (e.g. a bundled Inter/Roboto via `FontLoader`), so text renders as glyphs rather than the test font's boxes.

## 🗺️ 5. Phased Implementation Plan

### Phase 0 — Repository skeleton and toolchain pinning (1–2 days)

```
shirotaru/
├── Cargo.toml                 # host workspace: crates/*, app/rust
├── rust-toolchain.toml        # pinned stable + targets: riscv32imc-unknown-none-elf, wasm32-unknown-unknown
├── deny.toml                  # cargo-deny policy
├── crates/
│   ├── shirotaru-proto/       # no_std: wire types, postcard framing, CRC, end (red/blue) + friendly-name constants, lever arms
│   ├── shirotaru-fw-logic/    # no_std: debounce, ring buffer, ACK window, sync estimator, FIFO timestamping — host-testable
│   └── shirotaru-fusion/      # std: fusion, LTTB, per-plane error, time-warp, drift detector, CSV import/export, zip
├── firmware/                  # separate workspace (own Cargo.lock, .cargo/config.toml target = riscv32imc); thin esp-hal binary
│                              #   features: topology-single | topology-paired-master | topology-paired-follower (exactly one)
├── app/                       # Flutter (Android, iOS, Web)
│   └── rust/                  # flutter_rust_bridge crate wrapping shirotaru-fusion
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
1. **Long-bus spike (`single`).** With the ESP at 75 cm from the blue tip, read both IMUs over full-length branch cables (~104 cm red, ~72 cm blue) (with the series resistors, pull-ups and decoupling from §1.1.1) at 104 Hz for 30 minutes. Count CRC/NACK errors and FIFO overruns. Choose option A (separate I²C + SPI buses, preferred), B (I²C star) or C (SPI star) within the [pin requirements](#112-pin-requirements), and record the decision and the GPIO mapping.
2. **Coexistence spike (`paired`).** Run ESP-NOW receive and a BLE GATT peripheral at the same time on the C3 at the target data rate. Stack: `esp-hal`, `esp-radio` (formerly `esp-wifi`) for ESP-NOW and the BLE controller (with its `coex` feature), `trouble-host` for GATT, `esp-rtos` + `embassy` for async. Versions and the compatibility constraint are in [§14.1](#141-firmware-firmware-riscv32imc-unknown-none-elf). Measure packet loss and latency. If it is not acceptable, `single` remains the supported topology and `paired` is deferred.
3. **Topology selection:** Cargo features with a `compile_error!` guard for exactly one, plus `SHIROTARU_STICK_ID` for the paired variants. Topology-specific code stays in the binary (task wiring); `shirotaru-fw-logic` stays topology-agnostic.
4. **Sampling:** LSM6DS3 FIFO at 104 Hz, polled every ~50 ms (two IMUs on one ESP in `single`), raw `i16` values, no floats, `WHO_AM_I` check for DS3/TR-C.
5. **Sync (`paired`):** beacon with stick ID and an offset+skew estimator (logic in `shirotaru-fw-logic`).
6. **Buffering and ACK window:** ≥15 s ring buffer, cumulative ACK, `Gap` reporting.
7. **Button:** debounce, `press_start`/`press_end` only.
8. **Battery:** ADC on the gateway, `Battery` message on connect and every 30 s (decision Q7); `unknown` when the battery pin is left out.
9. **Power (deep sleep):**
   - **Sleep after 1 minute without movement**, connected or not. A still detector in `shirotaru-fw-logic` works on raw counts: gyroscope norm below ~3 °/s and accelerometer norm within ±0.05 g of 1 g on every IMU.
   - Before sleeping, the gateway sends `PowerNotice(no_motion)` and puts the IMUs in power-down. The app ends and stores the session and plays the `stick_sleeping` clip. A still pause longer than 1 minute therefore ends a session.
   - **Wake only on the button** (a GPIO0–5 deep-sleep wake source, [§1.1.2](#112-pin-requirements)).
   - `paired`: the master sets the sleep flag in its beacon and the follower sleeps too (also after 10 s without beacons). The follower wakes on the IMU's wake-up interrupt (INT1) when the stick moves, or, without that pin, on a ~2 s timer to listen for beacons.
10. **Firmware updates:** flashing over USB-C with `espflash` is enough for now; version and topology reported in `DeviceInfo`.

**Done when** (per topology):

- **Both:** a 30-minute host-logged capture shows no gaps over a stable link; a 10 s link interruption recovers without loss; button events arrive in the gateway's timebase.
- **`single`:** zero bus errors on both branch cables.
- **Both:** the stick sleeps after 1 minute without movement and wakes on the button.
- **Both:** no brown-out resets during 30 minutes of continuous BLE streaming on battery power.
- **`paired`:** sync residual < 1 ms, and a second stick with a different ID nearby does not interfere.

### Phase 2 — Rust core: fusion and analysis primitives (2–3 weeks)

- **Fusion:** a rigid-body orientation estimate (complementary filter or Madgwick-style gradient filter, using both IMUs and the known lever arms). It returns `(timestamp, quaternion)` at 104 Hz. The floor-zero supplies the body-to-room rotation; session-zero resets yaw.
- **Yaw drift (decision Q2):** session-zero is the primary mitigation. A **drift detector** estimates gyro bias during still intervals and from red/blue gyro disagreement (both measure the same rigid-body rotation), accumulates the yaw uncertainty since session-zero, and raises a `DriftSuspected` event past a threshold (e.g. 5°). The app shows a **non-blocking banner that opens the reset view**. A zero-angular-rate update is optional and may be added later.
- **Error, margin and cue logic:** the [§2.4](#24-thrust-angle-per-plane-error-and-accuracy) per-plane errors, the `margin_deg` / accuracy function, and the cue-interval mapping.
- **Downsampling:** **LTTB** for 2D time series (it is a 1-D algorithm). For the 3D trail, use time-uniform decimation or Ramer–Douglas–Peucker in 3D. The target is at most a few thousand points per visible window.
- **CSV (decision Q10):** export and **import** with the schema in [§7](#-7-data-layer-and-export). Round-trip tested. Optional zip using the `zip` crate, so zipping also works on web.
- **WASM:** `shirotaru-fusion` must compile to `wasm32-unknown-unknown` for the web build.

**Done when:** fusion on a synthetic rotation dataset (generated from a known quaternion trajectory) stays within ≤1° of ground truth for pitch and roll and ≤2° for yaw after 60 s; CSV round-trip is bit-exact for raw columns.

### Phase 3 — Flutter shell, bridge, BLE connection (1–2 weeks)

- `flutter_rust_bridge`. **Synchronous FFI** calls for per-packet work (parse and fuse one ~100 ms packet), async calls for session-level work (open, export, import). On web, frb's WASM mode needs cross-origin isolation headers (COOP/COEP) on the host.
- Theme from the [§4](#-4-visual-design-system-monochrome-simple-stick-recognisable) tokens (`ColorScheme.light` / `.dark`).
- **BLE client** (`universal_ble` first, `flutter_reactive_ble` as the fallback; choose after testing reconnection on both platforms, see [§14.3](#143-app-flutter-app)). Permissions, given the minimum versions in [§1.3](#13-target-platforms):
  - **Android (`minSdk` 33):** `BLUETOOTH_SCAN` (with `neverForLocation`) and `BLUETOOTH_CONNECT`; `POST_NOTIFICATIONS` (runtime, needed for the foreground-service notification and the call-back); `FOREGROUND_SERVICE` plus `FOREGROUND_SERVICE_CONNECTED_DEVICE` (and `FOREGROUND_SERVICE_MEDIA_PLAYBACK` if that type is used), required when targeting API 34+. The legacy `BLUETOOTH`/`ACCESS_FINE_LOCATION` permissions are not needed.
  - **iOS 26:** `NSBluetoothAlwaysUsageDescription`, notification authorisation, and the time-sensitive notifications entitlement for the call-back.
- **Connection state machine:** `disconnected → scanning → connecting → handshake (DeviceInfo, version check, topology) → connected → degraded (link stalled; in paired also: follower missing or sync lost) → reconnecting`. Every state has a UI representation. In `single`, the follower and sync states never occur and their UI is hidden. The app remembers the gateway's MAC for reconnecting and shows the **friendly names "Red end" / "Blue end" from constants** for the two ends (decision Q8).
- **Background operation:** an Android foreground service (type `connectedDevice`, with `mediaPlayback` if needed for cues) and the iOS `bluetooth-central` + `audio` background modes, so sessions, drills and warnings keep running with the screen off.
- **Battery UI:** a battery indicator in the app bar, a warning below a threshold (e.g. 15%), and a stronger warning before a session starts if the charge is unlikely to last. All hidden when the battery pin is left out.

**Done when:** connect, reconnect and background operation work for 30 minutes with the screen off on one Android 13+ and one iOS 26 phone (whatever models are available at testing).

### Phase 4 — Calibration, session flows, live view, audio (2 weeks)

- **Setup view (floor-zero):** "Stand facing shomen. Lay the stick flat on the floor in front of you, **button face up**, red tip towards shomen, blue tip towards you, USB-C to your right. Hold still." Runs the [§2.2](#22-body-frame-and-calibration) checks, including on-screen confirmation of the red-to-shomen direction, and stores the rotation.
- **Reset view:** the session-zero flow. Reached from the session start and from the drift banner.
- **Session start:** waits for a `click`, marks session-zero, starts recording.
- **Button routing:** `click` is used only in setup, reset and session dialogs and is ignored elsewhere. **Long press is handled globally**; see below.
- **Long press = "come back to the app" (call-back).** When someone else is using the phone, a long press on the stick should pull the phone back to Shirotaru. Platform limits:
  - **Android:** posts a high-priority notification and plays a call-back audio clip. Bringing the app to the front automatically (a full-screen intent) is restricted on Android 14+ to calling and alarm apps, so tapping the notification is the reliable path.
  - **iOS:** apps cannot bring themselves to the front. The app posts a time-sensitive notification (needs the entitlement from Phase 3) and plays the audio clip.
  - It works only while the app is alive in the background with BLE connected. That is guaranteed during a session (foreground service / background modes), not after the OS has terminated the app.
- **Live view (battery-conscious):** fusion runs at 104 Hz in Rust; the UI samples the latest pose at **20 Hz** with exponential smoothing and draws only the stick and a short trailing polyline. Chart layout is skipped. Rendering pauses when the app is backgrounded or the screen is off; **recording, drill cues and warnings continue**.
- **Audio (decision Q5):**
  - **Cue beeps:** a low-latency synthesised tone, generated rather than played from a file. Use a soft envelope (≈10 ms attack/release), a mid frequency (≈600–900 Hz) and a user-adjustable volume, so it is less annoying. A library with waveform generation such as `flutter_soloud` is the candidate; **measure the jitter on the target phones in this phase**.
  - **Pre-recorded clips** for when the phone is not close: link/sync stalled (Q1), call-back (long press), low battery, stick going to sleep. In English, Finnish and Japanese. Every clip, its spoken words, filename and format are listed in **one place**, the [audio clip catalogue (§8)](#-8-audio-clip-catalogue). Placeholders ship until the real recordings exist.

**Done when:** floor-zero rejects a tilted or moving stick, the session flow works using only the stick button, cue jitter is < 20 ms on both test phones, and long press triggers the call-back with the screen off.

### Phase 5 — Post-session analysis (3–4 weeks)

The analysis screen opens a stored or imported session, runs fusion in Rust **once**, and presents coordinated views with a shared time cursor:

- **Acceleration and angular rate vs. time:** pick X/Y/Z/magnitude for each end and overlay any subset (`fl_chart` `LineChartBarData`). Pinch-zoom and pan use `FlTransformationConfig`.
- **Range selection:** a custom draggable overlay with handles drives the visible viewport (`fl_chart` has no built-in range selector). Gaps appear as hatched regions.
- **3D replay:** a scrubbable timeline, the full downsampled tip trail ([§2.3](#23-what-the-trail-means)), and red/blue ends.
- **Derived metrics:** tip angular velocity, acceleration magnitude, per-plane error and accuracy against the target.
- The series are prepared once per zoom level (LTTB per viewport) and held in a `ValueNotifier`, so gestures repaint only the chart.
- **Export (decision Q10):** CSV or zipped CSV through the platform share sheet.
- **Web:** this screen plus CSV import is the whole web app.

### Phase 6 — Gamification: thrust drills and kata mode (3–4 weeks)

- **Thrust drills:** `ThrustTarget { elevationDeg, azimuthDeg, rollDeg?, marginPct }`. The cue scheduler evaluates the [§2.4](#24-thrust-angle-per-plane-error-and-accuracy) per-plane errors at 20 Hz and uses the **worst used plane**, `e`:
  - `e` ≥ 45° (the reference) → a beep every **2 s**.
  - `margin_deg(marginPct)` < `e` < 45° → the interval **shrinks linearly** to a minimum (e.g. 250 ms) as `e` approaches the margin.
  - **On target** (every used plane within the margin) → **silence**.
  - Default `marginPct` 50 % (22.5°). The user lowers it in settings as they improve; the drill screen shows it as accuracy (100 − margin %).
  - **Starter presets** (editable): thrust at shomen level (0°, 0°), rising (+30°, 0°), descending (−30°, 0°), all with roll ignored.
- **Kata mode:** record a reference session (stored on the device only, decision Q3). Then apply **piecewise-linear time warps** ("slower here, faster here"). The warped reference supplies a target pose at each moment, and the same cue scheduler fires when the per-plane error (all three planes) exceeds the per-segment margin percentage, using the same `margin_deg` function. Design the warp model (monotonic knot list, evaluation, editing operations) and test it in `shirotaru-fusion` before building the UI.

## 🗄️ 6. Session Lifecycle Summary

`connect → (floor-zero if not stored) → session-zero (click) → recording [live view | drill | kata] → stop (click or UI) → stored → analysis → export`. A drift banner can interrupt **recording**, leading to reset view and back to recording; recording continues in the same session, with a re-zero marker.

## 💾 7. Data Layer and Export

- **Storage (decisions Q3, Q4):** on the device only, with one implicit user (no profiles). Each session is one append-only binary file of raw `shirotaru-proto` frames (cheap, lossless, can be re-fused when the algorithm improves) plus a metadata row in SQLite (date, duration, mode, calibration quaternion, gaps, firmware version). Size: ≈2.5 KB/s → ≈9 MB per hour.
- **Kata references** are sessions flagged as references, with their warp model stored alongside.
- **Web:** nothing is persisted; imported files are held in memory.
- **CSV export schema v1** (RFC 4180, `.` decimal separator, UTF-8, no comment lines; the version is identified by the exact header row):

  ```
  t_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,az_mps2,gx_radps,gy_radps,gz_radps,event
  ```

  - Times are µs since session-zero in the gateway's timebase. `end` is `red`/`blue`, the same in both topologies. SI columns are in the **calibrated body frame**, so the file replays without the device. Raw columns preserve exact values for round-trip import.
  - Non-sample rows leave the IMU columns empty and set `event` to one of `session_zero`, `re_zero`, `press_start`, `press_end`, `gap_start`, `gap_end`.
  - A second file, `…_meta.json`, holds the calibration, full-scale ranges, firmware version and app version. It is included in the zip, and the plain-CSV export offers it as well.

- **Filename (decision Q10):** `shirotaru_<session start, ISO 8601 basic format, local time with offset>.csv`, e.g. `shirotaru_20261201T154714+0200.csv`. The basic format avoids `:`, which is invalid in Windows and some Android file names. The zip option produces `shirotaru_20261201T154714+0200.zip` containing the CSV and the metadata file.

## 🔊 8. Audio Clip Catalogue

This section is the **single source of truth** for pre-recorded clips. When the repository is created it moves to `app/assets/audio/README.md` and this section links there. Cue beeps are synthesised at runtime ([Phase 4](#phase-4--calibration-session-flows-live-view-audio-2-weeks)) and are not clips.

**Languages:** English (`en`), Finnish (`fi`) and Japanese (`ja`). The clip language follows the app language setting, which defaults to the device locale and falls back to English. The app's UI text uses the same three languages (Flutter `gen-l10n`).

**Files:** `app/assets/audio/<lang>/<id>.mp3`, e.g. `app/assets/audio/fi/battery_low.mp3`.

| ID               | Trigger                                                                  | English                                              | Finnish                                           | Japanese                                                           |
| ---------------- | ------------------------------------------------------------------------ | ---------------------------------------------------- | ------------------------------------------------- | ------------------------------------------------------------------ |
| `link_stalled`   | 10 s without ACK progress, or follower data missing at the master (§3.2) | "Stick connection lost. Check the stick."            | "Yhteys sauvaan katkesi. Tarkista sauva."         | 「スティックとの接続が切れました。スティックを確認してください。」 |
| `callback`       | Long press on the stick button (Phase 4)                                 | "The stick is calling. Please return to the app."    | "Sauva kutsuu. Palaa sovellukseen."               | 「スティックが呼んでいます。アプリに戻ってください。」             |
| `battery_low`    | Stick battery below the warning threshold (e.g. 15 %, Phase 3)           | "Stick battery low."                                 | "Sauvan akku on vähissä."                         | 「スティックの電池残量が少なくなっています。」                     |
| `stick_sleeping` | `PowerNotice(no_motion)`: 1 minute without movement (Phase 1)            | "Stick going to sleep. Press the button to wake it." | "Sauva menee lepotilaan. Herätä se painikkeella." | 「スティックがスリープします。ボタンを押すと起動します。」         |

All clips are **placeholders** until recorded.

**Format (all clips):** MP3, mono, 44.1 kHz, 96 kbit/s CBR; at most 3 s; leading and trailing silence trimmed to ≤50 ms; peaks ≤ −1 dBFS, loudness normalised to about −16 LUFS so all clips play at the same volume. MP3 decodes on Android, iOS and web, and `flutter_soloud` loads it directly.

**Placeholders** are generated from the text above with a text-to-speech voice per language, in the final format and filename, so replacing them later is a file swap with no code change. Adding a clip means adding a row here first, with all three languages.

## 🧪 9. Testing Strategy

The most important rule is still **hardware tests never block PRs**.

### Unit tests (every push)

| Layer                | What to test                                                                                                                                                                                                  | Tool                                                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `shirotaru-proto`    | postcard round-trip, CRC, version handling, **property tests** on malformed frames                                                                                                                            | `cargo test`, `proptest`                                                                                                         |
| `shirotaru-fw-logic` | debounce, still detector (1-minute sleep), ring-buffer wrap, cumulative ACK, gap detection, offset+skew estimator, FIFO timestamp reconstruction                                                              | `cargo test` on the host (crate is `no_std` outside `cfg(test)`)                                                                 |
| `shirotaru-fusion`   | fusion against a **synthetic ground-truth trajectory**, LTTB/RDP, per-plane error (including near-vertical targets), `margin_deg` / accuracy, cue-interval mapping, time warp, drift detector, CSV round-trip | `cargo test`                                                                                                                     |
| Dart                 | widgets, theme tokens, chart-data transforms, cue scheduler, connection state machine, click/long-press derivation, golden images of key screens (including the 3D `CustomPainter`)                           | `flutter test`, with the Rust bridge **mocked** behind a Dart interface so plain `flutter test` does not need the native library |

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

## ⚙️ 10. GitHub Actions: Minimal CI Minutes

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
            firmware: ['firmware/**', 'crates/shirotaru-proto/**', 'crates/shirotaru-fw-logic/**']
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
          SHIROTARU_STICK_ID=0 cargo clippy --locked --release --features topology-paired-master -- -D warnings
          SHIROTARU_STICK_ID=0 cargo clippy --locked --release --features topology-paired-follower -- -D warnings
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
- Android debug APK build and `flutter build web --wasm`, with the WASM build of `shirotaru-fusion`.
- **iOS build** (`flutter build ios --no-codesign`) on a macOS runner **weekly**, not nightly, because macOS minutes cost 10× Linux minutes.
- Optional self-hosted job for `embedded-test` on real hardware.

### Manual workflows

- `update-goldens` (`workflow_dispatch`) regenerates and uploads golden images.

## 📋 11. Decisions Log

| #   | Topic                  | Decision                                                                                                                                                                                                                                                                                                                                            | Applied in                   |
| --- | ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| Q1  | ACK protocol           | **10 s** without acknowledged progress → dedicated warning audio clip (recorded later; placeholder until then) plus banner. Cumulative ACK, ≥15 s ring buffer, `Gap` reporting.                                                                                                                                                                     | §3.1, §3.2, Phase 1, Phase 4 |
| Q2  | Yaw drift              | **Session-zero before each session is enough.** The app detects suspected drift and shows a non-blocking banner that opens the reset view. Zero-angular-rate update is optional.                                                                                                                                                                    | §2, Phase 2, Phase 4         |
| Q3  | Kata reference storage | **On the device only.**                                                                                                                                                                                                                                                                                                                             | §7, Phase 6                  |
| Q4  | Users                  | **Single user**, no login or profiles.                                                                                                                                                                                                                                                                                                              | §0, §7                       |
| Q5  | Audio                  | **Low-latency synthesised soft beep** for cues; **pre-recorded clips** for messages when the phone is away (link/sync warning, call-back, low battery, stick sleeping).                                                                                                                                                                             | Phase 4, §8                  |
| Q6  | Phone link             | **Phone ↔ gateway over BLE.** In `paired` the follower reaches the master over ESP-NOW.                                                                                                                                                                                                                                                             | §1.2, §3                     |
| Q7  | Battery                | **Yes.** Telemetry on connect and every 30 s; one shared battery measured by the gateway.                                                                                                                                                                                                                                                           | §1.1, §3, Phase 1, Phase 3   |
| Q8  | End identity           | **Friendly names "Red end" / "Blue end" from constants** in `shirotaru-proto`. Data is tagged by end, not board; firmware roles come from the build-time topology, not a MAC table.                                                                                                                                                                 | §1.2, Phase 3                |
| Q9  | Haptics                | **None.**                                                                                                                                                                                                                                                                                                                                           | §0 non-goals                 |
| Q10 | Export                 | **CSV**, filename `shirotaru_<ISO 8601 date-time>.csv`, optional **zip**. CSV also importable (web viewer).                                                                                                                                                                                                                                         | §7, Phase 5                  |
| D1  | Frame                  | X forward / Y left / Z up (right-handed). Floor-zero: standing facing shomen, stick in front, **red towards shomen, blue towards the user**, button up, USB-C to the user's right → +X = blue→red, USB-C faces −Y.                                                                                                                                  | §2                           |
| D2  | Hardware               | ESP32-C3 + GY-LSM6DS3 (DS3 or DS3TR-C), 104 Hz.                                                                                                                                                                                                                                                                                                     | §1, §3                       |
| D3  | Platforms              | Android, iOS; Web as CSV viewer with known connectivity limits.                                                                                                                                                                                                                                                                                     | §1.3                         |
| D4  | Long press             | Global "call the phone back" (notification plus audio clip; platform limits apply).                                                                                                                                                                                                                                                                 | Phase 4                      |
| D5  | 3D                     | `CustomPainter` + `vector_math`.                                                                                                                                                                                                                                                                                                                    | §4                           |
| D6  | Topology               | **Build-time Cargo feature:** `topology-single` (one ESP 75 cm from the blue tip, two IMUs at the tips), `topology-paired-master` or `topology-paired-follower` (exactly one). Paired builds also take `SHIROTARU_STICK_ID`. Master = red end = gateway. `single` is built first and is the fallback if coexistence fails.                          | §1.2, Phase 1, §10           |
| D7  | Electrical protection  | Cell with built-in protection, protected charger, switch, PTC fuse, reverse-polarity MOSFET, OR-ing diode to each board's 5V pin, bulk and decoupling capacitors, pull-ups, series resistors, ESD arrays, keyed connectors. IMUs on 3V3 only.                                                                                                       | §1.1.1, Phase 1              |
| D8  | Physical layout        | `single` ESP **75 cm from the blue tip**. Button in a **small recessed hole 80 cm from the blue tip** in both topologies, on a gateway GPIO through a series resistor (`paired`: master, ~1 m line). Protected 1S cell near the centre with thick power wires. ESP USB-C faces right (−Y). Other mechanical details are settled with the prototype. | §1.1, §1.1.1, §1.2           |
| D9  | Pins                   | The board is chosen from [§1.1.2](#112-pin-requirements): full `single` = 7 GPIOs (2 in GPIO0–5, one ADC1); master 4; follower 3. Drop order: battery voltage → follower INT1 wake → second IMU bus.                                                                                                                                                | §1.1.2, §3, Phase 1          |
| D10 | Stick size             | **182 cm long, 30 mm diameter.** IMU lever arms ±88 cm; 3D mesh to scale.                                                                                                                                                                                                                                                                           | §0, §2.2, §2.3, §4           |
| D11 | Accuracy margin        | Error measured **per plane** (XY, XZ, YZ). Margin = percentage of **45° per plane**, **default 50 %** (22.5°), lowered as the user improves. UI shows **accuracy = 100 − margin %**. One shared `margin_deg` function.                                                                                                                              | §2.4, Phase 2, Phase 6       |
| D12 | Audio clips            | Placeholders until recorded; text, filenames and format in one place; **English, Finnish, Japanese**.                                                                                                                                                                                                                                               | §8, Phase 4                  |
| D13 | Platforms and devices  | **Android 13 (API 33)+, iOS 26+**; any phone with BLE access from Flutter; no fixed test devices. Web stays a CSV viewer.                                                                                                                                                                                                                           | §1.3, Phase 3                |
| D14 | Distribution           | Apple Developer account, TestFlight and web hosting with COOP/COEP are available; not documented in this plan.                                                                                                                                                                                                                                      | —                            |
| D15 | IMU orientation        | Mirrored: component side up, printed +X towards its own tip. Red `R_sb` = identity, blue `R_sb` = 180° about Z. Adjusted when the hardware exists.                                                                                                                                                                                                  | §2.2                         |
| D16 | Deep sleep             | **Sleep after 1 minute without movement; wake on the button.** `PowerNotice` tells the app first.                                                                                                                                                                                                                                                   | §3, Phase 1, §8              |
| D17 | Name                   | **Shirotaru** everywhere: `shirotaru-*` crates, BLE name `shirotaru-<id>`, `SHIROTARU_STICK_ID`, export files `shirotaru_<date-time>`.                                                                                                                                                                                                              | all                          |

## ❓ 12. Remaining Open Questions

All questions so far are answered and recorded as decisions (Q1–Q10, D1–D17).

**To verify when the hardware exists** (defaults are in place, so this does not block software work):

| #   | Item                                                                                                       | Where   |
| --- | ---------------------------------------------------------------------------------------------------------- | ------- |
| H1  | Actual IMU breakout orientation; adjust `R_sb` if it differs from D15.                                     | §2.2    |
| H2  | ESP and IMU modules bought: GPIO mapping against §1.1.2, and which §1.1.1 parts are already on the boards. | §1.1    |
| H3  | Bus option for `single` (A or B), from the long-bus spike.                                                 | Phase 1 |
| H4  | Mechanical mounting inside the stick, decided with the prototype.                                          | —       |

**Defaults chosen in this revision; confirm or correct:**

| #   | Default                                                                                   | Where          |
| --- | ----------------------------------------------------------------------------------------- | -------------- |
| C1  | Thrust drills ignore roll unless the target sets it; kata mode uses all three planes.     | §2.4, Phase 6  |
| C2  | Starter thrust presets: shomen level (0°), rising (+30°), descending (−30°).              | Phase 6        |
| C3  | A still pause longer than 1 minute ends the session (the stick sleeps).                   | Phase 1 step 9 |
| C4  | `paired`: the button is wired to the master (~1 m line), not to the follower.             | §1.1           |
| C5  | The app's UI text is also localised in English, Finnish and Japanese, not only the clips. | §8             |
| C6  | Clip wording in §8, especially the Finnish and Japanese texts.                            | §8             |

## ⚠️ 13. Risks

| Risk                                                                         | Impact                                                                 | Mitigation                                                                                                                                                            |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BLE + ESP-NOW coexistence on a single-core C3 (`paired`)                     | Packet loss, latency                                                   | Spike in Phase 1; fallback: `topology-single`                                                                                                                         |
| Long IMU cables (~104 cm and ~72 cm from the ESP) in `single`                | Bus errors, corrupted samples                                          | Spike in Phase 1; separate buses per IMU (option A), 100 kHz I²C with 2.2 kΩ pull-ups, series damping resistors, twisted pairs; CRC/NACK counters reported to the app |
| Electrical damage (short, reversed connector, USB back-feed, ESD, brown-out) | Destroyed boards or battery hazard                                     | §1.1.1 protection parts; bench-supply bring-up before the battery is connected                                                                                        |
| Too few free GPIOs on the chosen ESP board                                   | Features lost or riskier bus                                           | Choose the board from [§1.1.2](#112-pin-requirements); drop pins in the stated order                                                                                  |
| Stick sleeps during a still moment of practice                               | Session ends unexpectedly                                              | `PowerNotice` and the `stick_sleeping` clip; still detector thresholds tuned on real practice data                                                                    |
| Two sticks in one dojo (`paired`)                                            | Follower syncs to the wrong master                                     | Build-time `SHIROTARU_STICK_ID` in beacons and packets                                                                                                                |
| LSM6DS3 is NRND; module variants differ                                      | Supply, driver differences                                             | Support DS3 and DS3TR-C via `WHO_AM_I`; keep the driver behind `ImuRead`                                                                                              |
| Mobile OS background limits                                                  | Lost data or cues with the screen off; long-press call-back unreliable | Foreground service and background modes; test early on real phones; document the limits                                                                               |
| Audio jitter on some phones                                                  | Drill cues feel imprecise                                              | Synthesised tone; measure in Phase 4; adjustable lookahead                                                                                                            |
| Yaw drift during long kata                                                   | Kata comparison inaccurate                                             | Session-zero, drift detector and banner; optional ZARU later                                                                                                          |
| `fl_chart` performance with dense series                                     | Janky zoom                                                             | LTTB per viewport, `ValueNotifier` isolation                                                                                                                          |

## 📦 14. Libraries

Versions are the latest releases on crates.io / pub.dev as of **2026-12-01** that **work together**. They go into `Cargo.lock` / `pubspec.lock` in Phase 0, and Renovate keeps them current after that (§10). When upgrading, move the esp-rs crates (`esp-hal`, `esp-rtos`, `esp-radio`, `esp-alloc`, `esp-println`, `esp-backtrace`, `esp-bootloader-esp-idf`) **as one set**, because each release pins a narrow `esp-hal` range.

### 14.1 Firmware (`firmware/`, `riscv32imc-unknown-none-elf`)

**Compatibility constraint.** On crates.io, `esp-radio` 0.18.0 still requires `esp-hal ~1.1`, and `esp-rtos` 0.4.0 requires `esp-hal ~1.2`. The only released `esp-radio` for `esp-hal` 1.2 is **`1.0.0-beta.1`** (beta.2 is yanked). It uses `bt-hci` 0.9, so the BLE host must be **`trouble-host` 0.7** (0.8 moved to `bt-hci` 0.10, which only unreleased `esp-radio` on `main` matches). Pin the pre-release exactly (`=1.0.0-beta.1`). Move to `esp-radio` 1.0 + `trouble-host` 0.8 together once `esp-radio` 1.0 is stable.

| Crate                                                                                                                                                       | Version       | Features / notes                                                                                                 | Used for                                                                                            |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- | ---------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| [`esp-hal`](https://docs.espressif.com/projects/rust/esp-hal/latest/esp32c3/esp_hal/)                                                                       | 1.2.3         | `esp32c3`, `unstable` (required by `esp-radio` and `esp-rtos`)                                                   | GPIO, I²C, SPI, ADC1 (battery), RTC/deep sleep and wake sources, USB-Serial-JTAG, timers            |
| [`esp-rtos`](https://docs.espressif.com/projects/rust/esp-rtos/latest/esp32c3/esp_rtos/)                                                                    | 0.4.0         | `esp32c3`, `embassy`, `esp-radio`                                                                                | Scheduler and `embassy-time` driver; replaces the old `esp-hal-embassy`; runs the radio's tasks     |
| [`esp-radio`](https://docs.rs/esp-radio/1.0.0-beta.1/esp_radio/)                                                                                            | =1.0.0-beta.1 | `esp32c3`, `unstable`, `ble` (gateway), `esp-now` (`paired`), `coex` (`paired-master` only). Formerly `esp-wifi` | BLE controller (HCI for TrouBLE) and ESP-NOW                                                        |
| [`esp-alloc`](https://docs.rs/esp-alloc/latest/esp_alloc/)                                                                                                  | 0.11.0        | `esp32c3`                                                                                                        | Small heap required by `esp-radio`; application code stays allocation-free                          |
| [`esp-bootloader-esp-idf`](https://docs.rs/esp-bootloader-esp-idf/latest/esp_bootloader_esp_idf/)                                                           | 0.6.0         | `esp32c3`                                                                                                        | App descriptor that the ESP-IDF 2nd-stage bootloader and `espflash` require                         |
| [`esp-backtrace`](https://docs.rs/esp-backtrace/latest/esp_backtrace/)                                                                                      | 0.20.0        | `esp32c3`, `panic-handler`, `defmt`                                                                              | Panic handler with a backtrace                                                                      |
| [`esp-println`](https://docs.rs/esp-println/latest/esp_println/)                                                                                            | 0.18.0        | `esp32c3`, `jtag-serial`, `defmt-espflash`                                                                       | Logging over USB-Serial-JTAG, decoded by `espflash monitor`                                         |
| [`defmt`](https://defmt.ferrous-systems.com/)                                                                                                               | 1.2.0         | —                                                                                                                | Compact logging (also used by `embedded-test` and `probe-rs`)                                       |
| [`embassy-executor`](https://docs.embassy.dev/embassy-executor/)                                                                                            | 0.10.0        | `defmt`                                                                                                          | Async tasks: IMU polling, BLE, ESP-NOW, button, battery                                             |
| [`embassy-time`](https://docs.embassy.dev/embassy-time/)                                                                                                    | 0.5.1         | `defmt`                                                                                                          | µs timebase, timers, the 50 ms FIFO poll, the 1 s beacon                                            |
| [`embassy-sync`](https://docs.embassy.dev/embassy-sync/)                                                                                                    | 0.8.0         | —                                                                                                                | Channels and signals between tasks (packets, ACKs, button events)                                   |
| [`embassy-futures`](https://docs.embassy.dev/embassy-futures/)                                                                                              | 0.1.2         | —                                                                                                                | `select` / `join` in task loops                                                                     |
| [`embassy-embedded-hal`](https://docs.embassy.dev/embassy-embedded-hal/)                                                                                    | 0.6.0         | Only for bus options B/C                                                                                         | Sharing one I²C/SPI bus between the two IMUs                                                        |
| [`trouble-host`](https://docs.rs/trouble-host/0.7.0/trouble_host/)                                                                                          | 0.7.0         | `peripheral`, `gatt`, `derive`, `defmt`                                                                          | BLE GATT peripheral: advertising as `shirotaru-<id>`, notifications, the `Ack` write characteristic |
| [`bt-hci`](https://docs.rs/bt-hci/0.9.0/bt_hci/)                                                                                                            | 0.9.x         | Must match `esp-radio` and `trouble-host`                                                                        | HCI types connecting the `esp-radio` controller and TrouBLE                                         |
| [`embedded-hal`](https://docs.rs/embedded-hal/latest/embedded_hal/) / [`embedded-hal-async`](https://docs.rs/embedded-hal-async/latest/embedded_hal_async/) | 1.0.0         | —                                                                                                                | `I2c` / `SpiDevice` traits under the IMU driver and `ImuRead`                                       |
| [`static_cell`](https://docs.rs/static_cell/latest/static_cell/)                                                                                            | 2.1.1         | —                                                                                                                | `'static` storage for radio, BLE stack and ring buffers without an allocator                        |
| [`heapless`](https://docs.rs/heapless/latest/heapless/)                                                                                                     | 0.9.4         | —                                                                                                                | Fixed-capacity `Vec`/`Deque` in `shirotaru-fw-logic` (ring buffer, beacon history)                  |
| [`postcard`](https://docs.rs/postcard/latest/postcard/)                                                                                                     | 1.2.0         | `default-features = false`, `heapless-v0_9` (+ `use-std` only in `shirotaru-fusion`)                             | Wire format in `shirotaru-proto` ([§3](#-3-wire-protocol))                                          |
| [`serde`](https://docs.rs/serde/latest/serde/)                                                                                                              | 1.0.229       | `default-features = false`, `derive`                                                                             | Derives for the `shirotaru-proto` messages                                                          |
| [`crc`](https://docs.rs/crc/latest/crc/)                                                                                                                    | 3.4.0         | —                                                                                                                | CRC-16 frame check in `shirotaru-proto`                                                             |
| [`embedded-test`](https://docs.rs/embedded-test/latest/embedded_test/)                                                                                      | 0.7.3         | `embassy`, `defmt` (dev-dependency)                                                                              | On-hardware tests with `probe-rs` ([§9](#-9-testing-strategy))                                      |

**IMU driver: write it in-house** as a small `embedded-hal-async` register driver (~200 lines) behind `ImuRead`. The existing crates do not fit: [`lsm6ds3tr`](https://docs.rs/lsm6ds3tr/latest/lsm6ds3tr/) 0.2.2 is blocking only, supports only the TR-C, and defines the FIFO registers but cannot read the FIFO; `lsm6ds33` is a different chip. Use `lsm6ds3tr` and the ST datasheet as the register reference. The driver needs: `WHO_AM_I` (0x69/0x6A), ODR/full-scale setup, FIFO in continuous mode at 104 Hz, FIFO level and pattern reads, power-down, and INT1 wake-up for the follower.

**Host tools** (not dependencies):

| Tool                                                                       | Version | Used for                                                             |
| -------------------------------------------------------------------------- | ------- | -------------------------------------------------------------------- |
| [`espflash`](https://github.com/esp-rs/espflash/tree/main/espflash#readme) | 4.7.0   | Flashing over USB-C and `espflash monitor` with defmt decoding       |
| [`probe-rs-tools`](https://probe.rs/docs/)                                 | 0.32.0  | Debugging and `embedded-test` runs over the built-in USB-Serial-JTAG |
| [`cargo-deny`](https://embarkstudios.github.io/cargo-deny/)                | latest  | Licence and advisory checks (§10)                                    |

General guide: [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/) and the [`esp-hal` examples](https://github.com/esp-rs/esp-hal/tree/main/examples) (`examples/ble`, `examples/esp-now`). The examples on `main` already use unreleased crate versions; read them from the tag that matches the pinned `esp-hal`.

### 14.2 App: Rust core (`shirotaru-fusion`, `app/rust`)

| Crate                                                                                                                                             | Version                                                           | Features / notes                                                                                                                            | Used for                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| [`flutter_rust_bridge`](https://cjycode.com/flutter_rust_bridge/)                                                                                 | 2.13.0                                                            | Same version as the Dart package and `flutter_rust_bridge_codegen` ([Phase 0](#phase-0--repository-skeleton-and-toolchain-pinning-12-days)) | Rust ↔ Dart bindings; WASM mode for the web build                                                                                 |
| [`nalgebra`](https://docs.rs/nalgebra/latest/nalgebra/)                                                                                           | 0.35.0                                                            | `default-features = false`, `std`                                                                                                           | `UnitQuaternion`, `Rotation3`, `Vector3`: fusion, `R_sb`, per-plane error ([§2.4](#24-thrust-angle-per-plane-error-and-accuracy)) |
| [`postcard`](https://docs.rs/postcard/latest/postcard/), [`serde`](https://docs.rs/serde/latest/serde/), [`crc`](https://docs.rs/crc/latest/crc/) | as in [§14.1](#141-firmware-firmware-riscv32imc-unknown-none-elf) | Through `shirotaru-proto`                                                                                                                   | Decoding stored and live frames                                                                                                   |
| [`csv`](https://docs.rs/csv/latest/csv/)                                                                                                          | 1.4.0                                                             | —                                                                                                                                           | CSV export and import ([§7](#-7-data-layer-and-export))                                                                           |
| [`zip`](https://docs.rs/zip/latest/zip/)                                                                                                          | 9.9.0                                                             | `default-features = false`, `deflate` (pure Rust: `zlib-rs` + `zopfli`, builds for `wasm32-unknown-unknown`)                                | Zipped export and import, also on web                                                                                             |
| [`serde_json`](https://docs.rs/serde_json/latest/serde_json/)                                                                                     | 1.0.154                                                           | —                                                                                                                                           | `…_meta.json`                                                                                                                     |
| [`thiserror`](https://docs.rs/thiserror/latest/thiserror/)                                                                                        | 2.0.21                                                            | —                                                                                                                                           | Error types that cross the bridge                                                                                                 |
| [`proptest`](https://docs.rs/proptest/latest/proptest/)                                                                                           | 1.12.0                                                            | dev-dependency                                                                                                                              | Property tests on malformed frames and CSV round-trip                                                                             |
| [`approx`](https://docs.rs/approx/latest/approx/)                                                                                                 | 0.5.1                                                             | dev-dependency (`nalgebra` implements its traits)                                                                                           | Float and quaternion assertions in the fusion tests                                                                               |

**Written in-house in `shirotaru-fusion`** (small, and the available crates do not fit):

- **Fusion filter.** [`ahrs`](https://docs.rs/ahrs/latest/ahrs/) 0.8 is a single-IMU Madgwick/Mahony port and still depends on `nalgebra` 0.34. The two-IMU rigid-body filter with lever arms needs its own code; `ahrs` serves as a reference.
- **LTTB and 3D Ramer–Douglas–Peucker.** The [`lttb`](https://docs.rs/lttb/latest/lttb/) crate has not been updated since 2020, and both algorithms are a few dozen lines.

### 14.3 App: Flutter (`app/`)

The Flutter SDK version is pinned in `.fvmrc`. The SDK packages `flutter_localizations` (gen-l10n, [§8](#-8-audio-clip-catalogue)), `flutter_test` and `integration_test` come with it.

| Package                                                                                            | Version | Platforms    | Used for                                                                                                                  |
| -------------------------------------------------------------------------------------------------- | ------- | ------------ | ------------------------------------------------------------------------------------------------------------------------- |
| [`flutter_rust_bridge`](https://pub.dev/documentation/flutter_rust_bridge/latest/)                 | 2.13.0  | all          | Runtime of the generated bindings                                                                                         |
| [`universal_ble`](https://pub.dev/documentation/universal_ble/latest/)                             | 3.4.2   | Android, iOS | **BLE client, first candidate** (BSD-3). Scan, connect, MTU, notifications, writes. The Phase 3 reconnection test decides |
| [`flutter_reactive_ble`](https://pub.dev/documentation/flutter_reactive_ble/latest/)               | 5.6.0   | Android, iOS | **BLE client, fallback candidate** (BSD-3)                                                                                |
| [`fl_chart`](https://pub.dev/documentation/fl_chart/latest/)                                       | 1.3.2   | all          | 2D charts, `FlTransformationConfig` zoom and pan (Phase 5)                                                                |
| [`vector_math`](https://pub.dev/documentation/vector_math/latest/)                                 | 2.4.4   | all          | Projection for the 3D `CustomPainter` ([§4](#-4-visual-design-system-monochrome-simple-stick-recognisable))               |
| [`flutter_soloud`](https://pub.dev/documentation/flutter_soloud/latest/)                           | 5.4.3   | all          | Synthesised cue beep (waveform) and MP3 clips ([§8](#-8-audio-clip-catalogue))                                            |
| [`sqflite`](https://pub.dev/documentation/sqflite/latest/)                                         | 2.4.6   | Android, iOS | Session metadata in SQLite ([§7](#-7-data-layer-and-export)). Web persists nothing, so no web driver is needed            |
| [`path_provider`](https://pub.dev/documentation/path_provider/latest/)                             | 2.1.6   | Android, iOS | Folder for the binary session files                                                                                       |
| [`shared_preferences`](https://pub.dev/documentation/shared_preferences/latest/)                   | 2.5.6   | all          | Settings: margin %, click/long-press thresholds, volume, language, remembered gateway MAC                                 |
| [`share_plus`](https://pub.dev/documentation/share_plus/latest/)                                   | 13.3.1  | all          | Export through the share sheet (Phase 5)                                                                                  |
| [`file_picker`](https://pub.dev/documentation/file_picker/latest/)                                 | 13.4.1  | all          | CSV/zip import, including the web viewer                                                                                  |
| [`permission_handler`](https://pub.dev/documentation/permission_handler/latest/)                   | 13.0.2  | Android, iOS | Runtime permissions for Bluetooth and notifications (Phase 3)                                                             |
| [`flutter_foreground_task`](https://pub.dev/documentation/flutter_foreground_task/latest/)         | 11.0.3  | Android      | Foreground service of type `connectedDevice` (+ `mediaPlayback`)                                                          |
| [`flutter_local_notifications`](https://pub.dev/documentation/flutter_local_notifications/latest/) | 23.0.4  | Android, iOS | Long-press call-back notification: high priority on Android, time-sensitive on iOS (Phase 4)                              |
| [`intl`](https://pub.dev/documentation/intl/latest/)                                               | 0.20.3  | all          | gen-l10n messages; number and date formatting                                                                             |
| [`mocktail`](https://pub.dev/documentation/mocktail/latest/)                                       | 1.0.5   | dev          | Mocking the Rust bridge and BLE behind Dart interfaces ([§9](#-9-testing-strategy))                                       |
| [`flutter_lints`](https://pub.dev/documentation/flutter_lints/latest/)                             | 6.0.0   | dev          | `flutter analyze` rules                                                                                                   |

- **Not chosen:** [`flutter_blue_plus`](https://pub.dev/packages/flutter_blue_plus) 2.x is technically a good fit, but it is under its own [FlutterBluePlus License](https://github.com/chipweinberger/flutter_blue_plus/blob/master/LICENSE.md), which requires a commercial licence for for-profit use. Use it only if both BSD candidates fail the reconnection test and the licence is acceptable. `sqlite3_flutter_libs` is end-of-life. `archive` is not needed because zipping happens in Rust.
- Live BLE on web is out of scope ([§1.3](#13-target-platforms)), so the BLE, storage, foreground-service and notification packages are used behind conditional imports and are never loaded on web.

## 🔗 15. References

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
