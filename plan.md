# Shirotaru — ESP32 Bo Stick Sensor and Flutter App: Implementation Specification

## 🧭 0. Overview

**Shirotaru** measures the motion of a bo (a 6-shaku wooden staff: **182 cm long, 30 mm in diameter**) with a **6-DoF IMU and a 3-axis magnetometer at each end** (glued side by side, close to each tip). The sensors are read either by **one ESP32-C3 wired to both ends** or by **two paired ESP32-C3 boards**, one per end. The variant is chosen at firmware build time ([§1.2](#12-topologies-build-time-setting)). A phone app records sessions, replays them in 2D charts and 3D, and runs audio-cued training drills: thrust-angle drills and kata comparison.

### Goals

- Record raw 6-DoF IMU data (104 Hz) and raw 3-axis magnetometer data (50 Hz) from both ends of the stick with a shared timebase.
- Keep heading stable at any stick speed: the magnetometers (gated, yaw-only) bound yaw drift, while the accelerometers keep supplying tilt ([§2.5](#25-magnetometers-and-heading-hold)).
- Do all fusion, scoring and analysis in the app (Rust core through `flutter_rust_bridge`). The firmware only samples, timestamps, buffers and transmits.
- Give audio-only feedback during practice, so the user does not need to look at the phone.
- Keep everything on the device: one implicit user, no accounts, no cloud. IDs and URLs are already owner-agnostic, so profiles and cloud can be added later without breaking links ([§15.3](#153-urls-and-routes)).
- Remember every setting, filter and view across restarts, and give every screen and every recording a URL ([§15](#-15-app-ui-specification)).
- Exchange sessions as ZIP with CSV and metadata by default; plain CSV remains available. Import on any platform, including web.

### Non-goals

- Absolute position tracking. A 9-axis sensor set (IMU + magnetometer) gives orientation reliably, not position (see [§2.3](#23-what-the-trail-means)).
- Haptic feedback of any kind. There are **no haptics anywhere**: no vibration motor on the stick and no phone vibration or haptic API call in the app (decision Q9, D34, [§15.9](#159-usability)).
- User accounts, profiles, cloud sync or sharing **for now** (decisions Q3, Q4). The routes and data model reserve room for them (D18).

### Glossary

| Term                     | Meaning                                                                                                                                               |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Shomen**               | The main (front) wall of the dojo. Defines the room's forward direction.                                                                              |
| **Floor-zero**           | One-time calibration with the stick lying on the floor. Fixes the body-to-room rotation.                                                              |
| **Session-zero**         | Short zero at the start of every session. Sets yaw = 0 at the practice spot and captures the local magnetic heading reference (decisions Q2, D33).    |
| **Heading hold**         | The magnetometers' gated, yaw-only correction that keeps yaw from drifting ([§2.5](#25-magnetometers-and-heading-hold)).                              |
| **Magnetic calibration** | Per-end hard-iron offset and soft-iron matrix, found by waving the stick through all orientations ([§2.5](#25-magnetometers-and-heading-hold)).       |
| **Red / Blue end**       | The two stick ends, each with one IMU and one magnetometer. In the floor-zero pose red points at shomen and blue points at the user.                  |
| **Topology**             | Firmware build-time setting: `single` (one ESP32-C3, both ends wired to it through an I²C switch) or `paired` (two ESP32-C3s, one IMU each).          |
| **Master / Follower**    | Roles in `paired`. The master is at the red end: it is the BLE gateway and time-sync master. The follower is at the blue end and syncs to the master. |
| **Gateway**              | The board the phone connects to over BLE: the only board in `single`, the master in `paired`.                                                         |
| **Burst / packet**       | One transmission unit of IMU samples (≈100 ms, see [§3](#-3-wire-protocol)).                                                                          |

#### Acronyms and units

| Term                                                          | Meaning                                                                                                                                                                                                                                                                    |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **IMU**                                                       | Inertial Measurement Unit. Here it combines a three-axis accelerometer (measures specific force, including the apparent effect of gravity at rest) and a three-axis gyroscope (measures rotation rate). The separate magnetometer measures the magnetic field for heading. |
| **DoF**, **ODR**, **FIFO**                                    | Degrees of freedom (six sensing axes for the IMU); output data rate (samples produced per second); first-in, first-out buffer (oldest samples read first).                                                                                                                 |
| **DRDY**, **OVL**, **INT1**                                   | Data ready, overflow, and interrupt output 1. DRDY and OVL are sensor status flags; INT1 can wake the paired follower on motion.                                                                                                                                           |
| **I²C**, **SDA**, **SCL**, **SPI**                            | Inter-Integrated Circuit, a two-wire bus with serial data and serial clock lines; Serial Peripheral Interface, a separate bus not used for these sensors.                                                                                                                  |
| **MCU**, **GPIO**, **ADC**, **RTC**                           | Microcontroller unit; general-purpose input/output pin; analog-to-digital converter; real-time clock and its low-power domain used for sleep and wake.                                                                                                                     |
| **USB-C**, **JTAG**, **VBUS**                                 | Universal Serial Bus Type-C connector; Joint Test Action Group debug interface; USB bus power rail.                                                                                                                                                                        |
| **1S**, **Li-ion**, **LiPo**, **SoC**                         | One cell in series; lithium-ion; lithium-polymer; state of charge (estimated percentage remaining).                                                                                                                                                                        |
| **V**, **A**, **mA**, **Ah**, **mAh**, **C-rate**             | Volts (voltage), amperes and milliamperes (current), ampere-hours and milliampere-hours (battery capacity: 1 Ah = 1,000 mAh). C-rate is current divided by rated capacity: 1 A from a 0.5 Ah cell is 2C.                                                                   |
| **3V3**, **GND**, **LDO**, **PCM**, **PTC**, **ESD**, **TVS** | 3.3 V rail; ground; low-dropout regulator; protection circuit module; positive-temperature-coefficient resettable fuse; electrostatic discharge; transient-voltage suppressor.                                                                                             |
| **BLE**, **ESP-NOW**, **PHY**                                 | Bluetooth Low Energy (phone link); Espressif's connectionless radio protocol (paired board link); physical layer (radio transmission mode).                                                                                                                                |
| **GATT**, **ATT**, **MTU**, **DLE**                           | Generic Attribute Profile; Attribute Protocol; Maximum Transmission Unit (maximum packet size at that layer); Data Length Extension (larger BLE link-layer packets).                                                                                                       |
| **ACK**, **NACK**, **CRC**                                    | Acknowledgement; negative acknowledgement (such as an I²C device not accepting a transfer); cyclic redundancy check (detects corrupted frames).                                                                                                                            |
| **MAC**, **RSSI**, **UUID**, **NVS**                          | Media Access Control address or layer, depending on context; received signal strength indicator; universally unique identifier; non-volatile storage.                                                                                                                      |
| **LTK**, **IRK**, **MITM**                                    | Long-term key for BLE encryption; identity resolving key for BLE private addresses; man-in-the-middle.                                                                                                                                                                     |
| **SI**, **Hz**, **dps**, **µT**, **G**                        | International System of Units; hertz (per second); degrees per second; microtesla and gauss (magnetic field, 1 G = 100 µT). Lowercase `g` denotes standard gravity in acceleration values.                                                                                 |
| **AHRS**, **MARG**, **ESKF**                                  | Attitude and heading reference system; magnetic, angular rate and gravity sensing; error-state Kalman filter.                                                                                                                                                              |
| **LTTB**, **RDP**                                             | Largest-Triangle-Three-Buckets (downsamples chart series); Ramer–Douglas–Peucker (simplifies trails).                                                                                                                                                                      |
| **API**, **FFI**, **DI**, **UI**                              | Application programming interface; foreign function interface (Rust–Dart calls here); dependency injection; user interface.                                                                                                                                                |
| **CSV**, **JSON**, **WASM**, **OPFS**                         | Comma-separated values; JavaScript Object Notation; WebAssembly; origin private file system (browser-local storage).                                                                                                                                                       |
| **COOP**, **COEP**, **SPA**                                   | Cross-Origin-Opener-Policy and Cross-Origin-Embedder-Policy (web headers for cross-origin isolation); single-page application.                                                                                                                                             |
| **CI**, **PR**, **SDK**, **WCAG**                             | Continuous integration; pull request; software development kit; Web Content Accessibility Guidelines.                                                                                                                                                                      |
| **CBR**, **dBFS**, **LUFS**                                   | Constant bit rate; decibels relative to full scale (peak level); loudness units relative to full scale (perceived loudness).                                                                                                                                               |

## 🔩 1. Hardware and System Architecture

### 1.1 Bill of materials (per stick)

**Board model:** ESP32-C3 SuperMicro in `single` and on both ends in `paired`. The sensor models are already decided (D2, D29). The remaining hardware details below are prototype starting points; see [§12](#-12-remaining-open-questions) for the prototype checklist.

| Item                                         | `single`                                                                                                                                                                                                         | `paired`                                                                             | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ESP32-C3 module/board                        | 1                                                                                                                                                                                                                | 2                                                                                    | Single-core RISC-V, BLE 5 + Wi-Fi (ESP-NOW). Built-in USB-Serial-JTAG, so `probe-rs` works without an external probe. `single`: mounted **75 cm from the blue tip**, close to the button and the battery. `paired`: one at each end. In both topologies the board's **USB-C faces right** (−Y in the floor-zero pose, [§2.1](#21-room-frame-right-handed-x-forward--y-left--z-up)). The board must provide the pins in [§1.1.2](#112-pin-requirements).        |
| GY-LSM6DS3 IMU breakout                      | 2                                                                                                                                                                                                                | 2                                                                                    | Bought separately from the ESP boards. Mounted **3 cm from each tip** in both topologies, mirrored ([§2.2](#22-body-frame-and-calibration)). 6-DoF accelerometer + gyroscope with on-chip FIFO. Many "GY-LSM6DS3" boards carry the **LSM6DS3TR-C**; firmware must check `WHO_AM_I` (`0x69` = LSM6DS3, `0x6A` = LSM6DS3TR-C) and support both. The original LSM6DS3 is marked NRND by ST.                                                                       |
| QMC5883L magnetometer module (GY-271 style)  | 2                                                                                                                                                                                                                | 2                                                                                    | Glued against each IMU, **component side up, same X arrow towards its own tip** (D15), as close to the IMU as possible. 3-axis, I²C only, **fixed address 0x0D**, no FIFO, 3V3 supply. Many "GY-271/GY-273" listings ship an **HMC5883L** (0x1E) instead; the firmware detects both ([§2.5](#25-magnetometers-and-heading-hold), Phase 1). Buy pin headers or wires of **non-ferrous** metal, because steel headers are magnetic.                              |
| I²C switch (TCA9543A / PCA9543A, 2 channels) | 1                                                                                                                                                                                                                | 0                                                                                    | At the ESP in `single` only. Both magnetometers share address 0x0D and both IMUs address 0x6A, so each tip branch gets its own switch channel: ESP → switch → red branch (channel 0) and blue branch (channel 1). Also halves the capacitance each segment sees. A spare channel pair of a TCA9548A breakout works too. `paired` needs no switch: each board's bus carries only its own IMU and magnetometer.                                                  |
| Push button                                  | 1                                                                                                                                                                                                                | 1                                                                                    | In a **small recessed hole 80 cm from the blue tip**, at the same spot in both topologies, so it is hard to press by accident; the app also ignores stray presses ([§3.4](#34-button-semantics)). Connected to a gateway GPIO through a series resistor ([§1.1.1](#111-protection-and-passive-components)). `single`: a ~5 cm wire to the ESP at 75 cm. `paired`: wired to the **master**; the button line runs ~1 m to the red end alongside the power wires. |
| Battery                                      | 1                                                                                                                                                                                                                | 1                                                                                    | **One shared protected 1S Li-ion/LiPo cell**, typically **3.7 V nominal, 4.2 V fully charged**, near the centre of the stick. The gateway measures cell voltage through a resistor divider when fitted. Size and qualify the cell for **at least 2 hours of continuous full use** in each topology (see below).                                                                                                                                                |
| Wiring along the stick                       | sensor branches from the ESP's I²C switch at 75 cm: ~72 cm to the blue tip and ~104 cm to the red tip (3V3 + GND + SDA + SCL, carrying that tip's IMU and magnetometer); short power and button wires to the ESP | thick power wires from the battery to each end board; ~1 m button line to the master | `single`: each tip's I²C branch runs from the switch to its tip (see the bus note below). `paired`: data between the boards goes over ESP-NOW.                                                                                                                                                                                                                                                                                                                 |
| Protection and passive parts                 | see [§1.1.1](#111-protection-and-passive-components)                                                                                                                                                             | see [§1.1.1](#111-protection-and-passive-components)                                 | Needed so the battery, the radio's current peaks and the long cables cannot damage the boards.                                                                                                                                                                                                                                                                                                                                                                 |

**`single` bus wiring.** The ESP sits 75 cm from the blue tip and the sensor pairs 3 cm from each tip, so the **blue branch is ~72 cm** and the **red branch ~104 cm**, in opposite directions. The C3 has **one** general-purpose I²C controller, and the magnetometers are I²C-only with a fixed address, so the design is:

- **ESP → 2-channel I²C switch → two branches.** Each branch carries that tip's IMU (`0x6A`, `SA0` low) and magnetometer (`0x0D`); the addresses repeat on the two branches, which the switch allows. Both IMUs are on I²C (no SPI).
- **Speed:** the switch isolates the branches, so each segment stays well under the 400 pF I²C limit. The target is **400 kHz** on the upstream bus (about 13 % bus load for two FIFO drains plus two magnetometer polls; about 50 % at 100 kHz). The Phase 1 spike checks 400 kHz and falls back to 100 kHz with fewer polls.
- **Fault isolation:** a short or a stuck line on one branch cannot take down the other. The optional switch `RESET` pin lets firmware recover a hung branch.
- Twisted pairs (SDA+GND, SCL+GND) and the series, pull-up, decoupling and ESD parts from [§1.1.1](#111-protection-and-passive-components). Phase 1 prototypes this on full-length cables before committing.

The pins needed, and which can be left out, are in [§1.1.2](#112-pin-requirements).

The sensors sit **3 cm from each tip**. These lever arms are compile-time constants in `shirotaru-proto`, and the 3D mesh colours the same 3 cm. The ESP's position does not affect the fusion; only the sensor positions matter. The magnetometer is glued to the IMU, so both share the same lever arm.

**Battery sizing for 2 hours of continuous full use.** Measure average current at the **battery terminals** for each complete topology: both sensor pairs at their specified rates, normal BLE streaming and acknowledgements, and in `paired`, both boards with ESP-NOW active. No USB power or time in deep sleep counts toward the two hours. Measuring at the cell includes regulator losses and board overhead. The paired value is the total for the shared cell, not a per-board value.

- Minimum usable capacity: `C_usable (Ah) = I_average (A) × 2 h`. To select a rated capacity, divide by the fraction expected to be usable before the system reaches its first safe operating limit. Include margin for voltage drop, cell aging and expected operating conditions; confirm it on the prototype.
- **Example only:** if `single` measures 100 mA and `paired` 200 mA, they need at least **0.20 Ah** and **0.40 Ah** usable (200 and 400 mAh). With an illustrative 80% usable fraction, this means rated capacities of at least **0.25 Ah** and **0.50 Ah** respectively. These are not measured currents or final cell sizes.
- Check the cell's continuous and pulse discharge ratings against measured current, including overlapping radio bursts in `paired`. Capacity in Ah is not a discharge-current rating. Qualify runtime down to the actual operating limit: the regulator may drop out or the board may brown out under load before the cell reaches its lower voltage limit.
- ESP32-C3 deep sleep reduces standby consumption between uses; it is not part of the continuous runtime budget. Measure sleep current on the complete stick, including any LED, regulator, sensor wake circuit and follower timer wakes.

#### 1.1.1 Protection and passive components

These are starting values. Before ordering, check them against the **schematics of the actual modules bought**: many ESP32-C3 boards already have an LDO, an input capacitor and USB ESD protection, and many GY-LSM6DS3 boards already have an LDO and 4.7–10 kΩ I²C pull-ups. The battery is a **1S Li-ion/LiPo cell with built-in protection** (3.0–4.2 V), close to the centre of the stick.

| Part                            | Qty `single`          | Qty `paired`   | Value / example                                                                          | Where                                                                                                     | Why                                                                                                                                                                                                                                                                  |
| ------------------------------- | --------------------- | -------------- | ---------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Protected cell                  | 1                     | 1              | 1S cell with built-in protection (PCM)                                                   | At the battery                                                                                            | Stops over-discharge, overcharge and short-circuit. An unprotected Li-ion cell must never be used.                                                                                                                                                                   |
| Charger with USB-C              | 1                     | 1              | TP4056 module _with_ protection (6-pin variant), charge current set to ≤0.5C of the cell | Centre, at the battery                                                                                    | Safe CC/CV charging. A TP4056 is not a power-path charger: either switch the load off while charging, or use a power-path charger (e.g. MCP73871).                                                                                                                   |
| Power switch                    | 1                     | 1              | Slide switch rated ≥1 A                                                                  | After the protection board                                                                                | Turns the stick fully off for storage and transport.                                                                                                                                                                                                                 |
| Resettable fuse (PTC)           | 1                     | 1              | ~500–750 mA hold current                                                                 | Battery + output, after the switch                                                                        | Limits current if a long cable is crushed or shorted.                                                                                                                                                                                                                |
| Reverse-polarity protection     | 1                     | 1              | P-MOSFET (e.g. AO3401) with a 100 kΩ gate-to-source resistor, or an ideal-diode IC       | After the fuse                                                                                            | A reversed connector cannot destroy the regulator or ESP.                                                                                                                                                                                                            |
| Battery/USB OR-ing diode        | 1                     | 2              | Ideal diode (e.g. LM66100) or low-Vf Schottky (e.g. SS14)                                | Between the battery line and each ESP board's 5V/VBUS pin                                                 | **Never connect the battery straight to a dev board's 5V pin**: with USB plugged in, USB 5 V would back-feed into the battery (and the battery into the computer). The diode lets USB and battery share the board's LDO safely.                                      |
| 3.3 V regulator                 | 0–1                   | 0–2            | Use the ESP board's own LDO if it is rated ≥500 mA; otherwise an AP2112K-3.3 (600 mA)    | Per ESP                                                                                                   | Radio transmit peaks reach ~350 mA. Weak LDOs (e.g. HT7333, 250 mA) cause brown-outs.                                                                                                                                                                                |
| Bulk capacitor, ESP 3V3         | 1                     | 2              | 100 µF low-ESR (≥10 V) + 10 µF ceramic                                                   | Close to the ESP module's 3V3/GND                                                                         | Supplies the radio's current peaks; prevents brown-out resets.                                                                                                                                                                                                       |
| Regulator input capacitor       | 1                     | 2              | 10 µF ceramic                                                                            | At the LDO input                                                                                          | Keeps the LDO stable, especially with long supply wires (`paired`).                                                                                                                                                                                                  |
| IMU and magnetometer decoupling | 2 sets                | 2 sets         | 100 nF ceramic at VDD and at VDDIO + 10 µF ceramic                                       | On or right next to each IMU and magnetometer breakout                                                    | Each sensor pair is at the end of a long wire; local charge prevents supply dips and noise in the readings.                                                                                                                                                          |
| I²C pull-ups                    | 3 pairs               | 1 pair         | 2.2 kΩ to 3V3                                                                            | `single`: upstream pair at the ESP and one pair per switch branch, at the switch. `paired`: at each board | Strong enough for long-cable capacitance. The IMU and magnetometer modules carry their own pull-ups in parallel; **keep every segment's total ≥1.5 kΩ (≤3 mA sink current)** by removing module pull-ups where needed.                                               |
| Series damping resistors        | 1 per bus line        | 1 per bus line | 33–100 Ω                                                                                 | At the driving end: SCL at the ESP (and at the switch for each branch)                                    | Damps ringing and reflections on the 72–104 cm cables and limits current if a line is shorted.                                                                                                                                                                       |
| I²C switch support parts        | 1 set                 | 0              | 100 nF at VCC, 10 kΩ pull-up on `RESET`, address pins tied                               | At the switch                                                                                             | Keeps the switch stable and lets the ESP reset it ([§1.1.2](#112-pin-requirements)).                                                                                                                                                                                 |
| ESD protection on cable lines   | 1 array per cable end | as needed      | Low-capacitance TVS array (e.g. PESD5V0S2BT, TPD4E05U06)                                 | Where each cable meets a board                                                                            | The stick is handled and struck; long exposed wires collect ESD that can kill GPIOs.                                                                                                                                                                                 |
| Button resistors and capacitor  | 1 set                 | 1 set          | 10 kΩ pull-up to 3V3, 1 kΩ series to the GPIO, optional 100 nF to GND                    | Near the ESP (in `paired`: at the master end of the ~1 m button line)                                     | The series resistor protects the GPIO against ESD on the button wire; in `paired` the long button line also gets a TVS (see ESD row). Firmware still debounces. The button pin must also be a deep-sleep wake source ([§1.1.2](#112-pin-requirements)).              |
| Battery voltage divider         | 1                     | 1              | 2 × 100 kΩ 1% + 100 nF ceramic at the ADC pin                                            | Gateway; ADC1 pin (GPIO0–4)                                                                               | Scales 4.2 V to ~2.1 V, within the ADC's range. The capacitor gives the ADC sample-and-hold a low source impedance. Draws ~21 µA all the time; optionally switch it with a P-MOSFET to save power in deep sleep. ADC2 cannot be used reliably while the radio is on. |
| Keyed connectors                | per cable end         | per cable end  | JST-PH (power) / JST-SH (signals), polarised                                             | All inter-board cables                                                                                    | Prevents plugging a cable in backwards or into the wrong socket. Add strain relief, because the stick vibrates and gets struck.                                                                                                                                      |
| Wire                            | —                     | —              | Power: **0.35–0.5 mm²**; signals 0.05–0.08 mm², twisted with GND                         | Along the stick                                                                                           | Thick power wires keep the drop small at ~350 mA peaks: over a ~1 m run (2 m round trip) 0.35 mm² drops ≈34 mV, 0.14 mm² ≈86 mV. Twisting reduces crosstalk and noise pickup.                                                                                        |

**Rules:**

- Power the IMUs **only from 3V3**, never from raw battery voltage. The LSM6DS3 VDD absolute maximum is 4.8 V, and its I/O lines must not exceed VDDIO + 0.3 V.
- No 5 V logic anywhere. The QMC5883L/HMC5883L modules have their own 3.3 V regulator: feed them **3V3**, never 5 V or raw battery voltage (the chips' VDD maximum is 3.6 V).
- **Magnetic hygiene** (the magnetometers sense the Earth's ~50 µT field, so a small error is large): no steel screws, caps, pin headers or wire ends within ~10 cm of a tip; keep the magnetometer **≥3 cm from supply wires, the ESP and the battery**; **twist** every supply pair with its return (an untwisted 350 mA radio-burst pair 1 cm away produces ~7 µT, comparable to the Earth field). The field-quality check in Phase 1 measures what remains.
- Before the first power-up, measure every rail with a multimeter, using a current-limited bench supply (e.g. 3.7 V, 300 mA limit) instead of the battery.

#### 1.1.2 Pin requirements

Verify the ESP32-C3 SuperMicro pin mapping and optional signals against these requirements during prototyping. **Full** means every feature in this plan works.

| Signal                        | Kind of pin                                                                                         | `single`  | `paired` master | `paired` follower | Can be left out?                                                                 |
| ----------------------------- | --------------------------------------------------------------------------------------------------- | --------- | --------------- | ----------------- | -------------------------------------------------------------------------------- |
| I²C SDA, SCL (sensor bus)     | Any free GPIO (the GPIO matrix routes the I²C controller to any pin)                                | 2         | 2               | 2                 | No                                                                               |
| I²C switch RESET (`single`)   | Any free GPIO                                                                                       | 1         | —               | —                 | **Yes:** a hung branch is then recovered only by the bus-clear and a power cycle |
| Button                        | **GPIO0, 1, 3, 4 or 5**: only GPIO0–5 can wake the C3 from deep sleep, and GPIO2 is a strapping pin | 1         | 1               | —                 | No: the session flow and wake-up depend on it                                    |
| Battery voltage               | **ADC1: GPIO0–4** (ADC2 is unreliable while the radio is on)                                        | 1         | 1               | —                 | **1st:** battery shown as unknown, low-battery warnings off                      |
| IMU INT1 wake (follower only) | **GPIO0, 1, 3, 4 or 5** (deep-sleep wake source)                                                    | —         | —               | 1                 | **2nd:** the follower wakes on a timer instead                                   |
| **Total: full / minimum**     |                                                                                                     | **5 / 3** | **4 / 3**       | **3 / 2**         |                                                                                  |

- **So the board must expose:** `single`: at least 5 usable GPIOs, of which 2 are in GPIO0–5 (not GPIO2), one of them ADC1-capable. `paired`: master 4 GPIOs (2 in GPIO0–5), follower 3 GPIOs (1 in GPIO0–5).
- **Drop order** when a board has fewer pins: (1) battery voltage; (2) follower INT1 wake; (3) the switch `RESET` in `single`. The I²C bus and the button are always needed.
- **What each drop costs:**
  - **Battery voltage:** `Battery` reports `unknown`; the battery indicator, the low-battery clip and the pre-session warning are hidden. `DeviceInfo` lists which optional pins are fitted.
  - **Follower INT1:** the follower wakes every ~2 s to listen for beacons, so it joins a few seconds later and uses more power while asleep.
  - **Switch `RESET`:** no feature is lost, but a stuck branch can only be cleared with the SCL bus-clear and a power cycle ([§1.1](#11-bill-of-materials-per-stick)).
- **IMU interrupt lines for the FIFO and magnetometer DRDY lines are not needed:** the firmware polls each IMU FIFO every ~50 ms (the FIFO holds several seconds at 104 Hz) and each magnetometer every 10 ms (it has no FIFO; the `MagPacket` status flags in [§3](#-3-wire-protocol) detect a missed sample).
- **Never use:** GPIO18/19 (USB-Serial-JTAG, needed for flashing and `probe-rs`) and GPIO12–17 (SPI flash on most modules). Strapping pins GPIO2, GPIO8 and GPIO9 must not be driven low at boot: never use them for the button or INT; GPIO8/9 are fine for I²C because the pull-ups hold them high.
- Board pin labels (D0, A0, …) differ between boards; map them to GPIO numbers from the pinout of the board actually bought.

### 1.2 Topologies (build-time setting)

The firmware is **one crate built in three variants**. Each variant is selected by exactly one Cargo feature; a `compile_error!` guard rejects zero or several:

| Feature                    | ESPs | Board role                                                                                                      | Radio use                         | Clock sync                   |
| -------------------------- | ---- | --------------------------------------------------------------------------------------------------------------- | --------------------------------- | ---------------------------- |
| `topology-single`          | 1    | Gateway. Reads both ends (IMU + magnetometer each), told apart by the I²C switch channel, a build-time constant | BLE only                          | None needed: one MCU clock   |
| `topology-paired-master`   | 2    | Red end: gateway, sync master, aggregator, reads its own IMU and magnetometer                                   | BLE + ESP-NOW                     | Sends sync beacons           |
| `topology-paired-follower` | 2    | Blue end: reads its own IMU and magnetometer and forwards packets to the master                                 | ESP-NOW only (no BLE advertising) | Follows the master's beacons |

- **Stick ID (`paired` only).** The paired variants also need a build-time stick ID. Set `SHIROTARU_STICK_ID` in the environment or in `.cargo/config.toml` `[env]`; read it with `env!` in the paired variants, where it is required, and with `option_env!` (default `0`) in `single`, where it only names the device. Beacons and packets carry this ID. A follower accepts only the master with the same ID, so two sticks in one dojo never cross-pair. The follower learns the master's MAC from the first matching beacon, so no MAC needs to be hard-coded. The BLE advertising name includes the ID (e.g. `shirotaru-7`), so the phone can tell sticks apart in either topology.
- **Fixed convention: master = red end.** This keeps the frame, the 3D legend and the CSV `end` column the same in both topologies without another setting.
- The firmware reports its topology in `DeviceInfo`. The app adapts: in `single` it hides sync-quality indicators and never waits for a second board.
- Build examples: `cargo build --release --features topology-single` and `SHIROTARU_STICK_ID=7 cargo build --release --features topology-paired-master`.

**`single` data flow:**

```
 Red IMU + mag (3 cm from tip) ◄═ ~104 cm, 4 wires ═╗       ╔═ ~72 cm, 4 wires ═► Blue IMU + mag (3 cm from tip)
                                                     ▼       ▼
                               ┌────── 75 cm from the blue tip ──────┐
                               │ I²C switch (ch0 red, ch1 blue)      │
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
- **Magnetometers** are not drawn in the `paired` diagram: each end board also reads a QMC5883L on the same I²C bus as its IMU (50 Hz, polled, no FIFO) and sends it as `MagPacket`s next to the `ImuPacket`s.
- **Battery and button** are not drawn above: the battery sits near the centre with thick power wires to both end boards; the button (80 cm from the blue tip) has a ~1 m line to the master.
- **Risk (`paired` only):** BLE and ESP-NOW share one radio and one CPU core on the C3. Phase 1 includes a coexistence spike before the protocol is frozen ([§13](#-13-risks)). If it fails, `single` is the ready-made fallback.

In both topologies the phone sees the same protocol, and samples are tagged by **end** (`red`/`blue`), not by board. The app and CSV do not care which topology produced the data.

### 1.3 Target platforms

| Platform    | Scope                                                                                                                                                                                                                                                                                                                          |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Android** | Full feature set. **Minimum Android 13 (API 33).** BLE runs in a foreground service so sessions and audio cues continue with the screen off.                                                                                                                                                                                   |
| **iOS**     | Full feature set within iOS background limits: `bluetooth-central` and `audio` background modes. **Minimum iOS 26.**                                                                                                                                                                                                           |
| **Devices** | No specific test devices are fixed; physical phones are available at testing time. The app must work on any phone that runs a supported OS version and gives Flutter Bluetooth LE access.                                                                                                                                      |
| **Web**     | **Analysis only:** import an exported CSV and view charts and the 3D replay. Imported sessions, settings and view state persist in browser storage (D19). Live connection is not supported: Web Bluetooth only works in Chromium browsers, not at all on iOS, and has no background operation. The Rust core is built to WASM. |

## 📐 2. Canonical Orientation Frame

### 2.1 Room frame (right-handed, X forward / Y left / Z up)

The floor-zero pose defines it. **You stand in the dojo facing shomen and lay the stick on the floor in front of you: red tip towards shomen, blue tip towards you, button face up, USB-C connectors pointing to your right.**

- **+X (forward):** the stick axis from the **blue tip to the red tip**, pointing at **shomen**. In body terms, +X points from the blue end to the red end.
- **+Z (up):** the **button face (the side with the button hole) and the top faces of the boards** point at the ceiling. At rest each accelerometer reads **+1 g on +Z** (the specific-force convention).
- **+Y (left):** follows from X × Y = Z. The **USB-C connectors face your right, which is −Y**.

### 2.2 Body frame and calibration

- The **body frame** equals the room frame when the stick is in the floor-zero pose.
- Each IMU has a constant **sensor-to-body rotation** `R_sb` (a ±90°/180° permutation matrix) that follows from how its breakout is mounted. Both are constants in `shirotaru-proto`, and the floor-zero routine checks them (gravity must appear on body +Z for both IMUs). Lever arms in the body frame: the red IMU at **+(L/2 − 3 cm)** on X, the blue IMU at **−(L/2 − 3 cm)**, where L = 182 cm, i.e. **±88 cm**.
- **IMU mounting (chosen; adjust when the hardware exists):** both breakouts lie **component side up** (sensor +Z = body +Z), with the sensor's printed **+X arrow pointing out towards its own tip**. The two IMUs therefore **mirror each other**: the red IMU's +Y points left (+Y), the blue IMU's +Y points right (−Y).
  - Red: `R_sb` = identity.
  - Blue: `R_sb` = 180° about Z, i.e. `diag(−1, −1, +1)`.
- **Magnetometer mounting (chosen; verify with the hardware):** each magnetometer is glued against its IMU, component side up, with its printed X arrow towards the same tip, so it has the **same mirrored mapping**, `R_sm` = `R_sb` of its end. The magnetometer chip's own axes can still differ from the IMU's (the HMC5883L even outputs X, Z, Y); the magnetic calibration wizard checks the mapping from data ([§2.5](#25-magnetometers-and-heading-hold)).
- The ESP boards are mounted with USB-C facing right (−Y); their orientation does not affect the fusion.
- Full-scale ranges (planned: accelerometer ±16 g, gyroscope ±2000 dps; tune once real thrust data exists) and the magnetometer range (planned ±2 G) are sent in the device-info message. The app then converts raw counts to SI units (µT for the magnetometer) without hard-coded assumptions.

**Floor-zero acceptance checks.** Before storing the body-to-room rotation, the app verifies:

1. **Level:** for both IMUs the gravity vector is within ≤2° of body +Z. The stick lies with its **button face up**, not tilted onto a side.
2. **Still:** the gyroscope norm stays below a threshold (e.g. 1.5 °/s) and the accelerometer norm stays within ±0.05 g of 1 g for **500 ms**.
3. **Consistent:** red and blue agree on the gravity direction within ≤2°. A larger difference means an IMU is mis-mounted or `R_sb` is wrong.
4. **Pointing:** the user confirms on screen that **red points at shomen**. Yaw cannot be verified from the accelerometers, so the first floor-zero defines yaw = 0 and the shomen direction on the user's word. Later floor-zeros are checked against the stored magnetic reference (check 5).
5. **Magnetic field sane** (when magnetometers are present): `|m|` of each end within 20–70 µT after calibration, the two ends agree within 10 % in magnitude and 15° in direction, and the field matches the previous floor-zero within 15° and 10 % (a mismatch is a warning, not a failure: the stick may be in a different spot).

If any check fails, the setup view shows which one failed and asks the user to reposition the stick.

### 2.3 What "the trail" means

Without absolute position, the app shows the trail as the **path of each tip** (red and blue) computed from orientation alone, **around a fixed pivot at the stick's centre** (tip radius 91 cm). It is a visual approximation of stick motion, not a measured trajectory. Analysis screens label it that way.

### 2.4 Thrust angle, per-plane error and accuracy

The **thrust direction** is the body +X axis (blue → red, i.e. the direction the **red tip** points) rotated into the room frame. A target gives the direction as **elevation** (degrees above the horizontal) and **azimuth** (degrees from shomen, positive to the left, i.e. towards +Y), plus an optional **roll** (twist about the stick axis).

**Per-plane error.** The error rotation `q_err = q_target⁻¹ ⊗ q_actual` is converted to a rotation vector in the target frame. Its three components are the errors in the three planes:

| Plane | Rotation about | Meaning                   | Thrust drills                     | Follow a path          |
| ----- | -------------- | ------------------------- | --------------------------------- | ---------------------- |
| XY    | Z              | left/right (azimuth)      | used                              | selectable; default on |
| XZ    | Y              | up/down (elevation)       | used                              | selectable; default on |
| YZ    | X              | twist of the stick (roll) | ignored unless the target sets it | selectable; default on |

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

### 2.5 Magnetometers and heading hold

Each tip carries a **QMC5883L** magnetometer (the HMC5883L is accepted through chip detection, D29) beside its IMU. It measures the Earth's field (~50 µT) in the sensor frame, which gives a reference that **does not depend on stick acceleration**. Accelerometers fail during hard thrusts (the plan gates them off, [Phase 2](#phase-2--rust-core-fusion-and-analysis-primitives-45-weeks)), and a gyro-only yaw drifts without bound (a 0.1 °/s residual bias is 6 °/min). The magnetometer bounds the yaw drift.

- **Role (D32):** the magnetometer corrects **yaw only**, gated by a trust score; the accelerometer keeps supplying roll and pitch. Full-vector magnetic correction is an experiment, off by default.
- **Calibration (per end, per stick):** `m' = S·(raw·k − h)`, with hard-iron offset `h` and soft-iron matrix `S`, fitted from a rotation sweep (wizard at `/stick/mag-cal`, [§15.7.4](#1574-stick-stick-and-zero-reset)). Quality: direction coverage ≥20 of 26 sphere bins, residual spread of `|m'|` <5 %, soft-iron condition number. The wizard also checks the magnetometer-to-body mapping `R_sm` from data: among the 24 proper axis permutations it picks the one that keeps the angle between field and gravity most constant (this also tests the mirrored mounting, H1).
- **Two tips become one reading (app side, `shirotaru-fusion`):** both calibrated readings, rotated into the body frame and time-aligned onto the fusion grid, describe the same vector, because the Earth field is uniform over 1.76 m. The combined field is `m_c = (m_red + m_blue)/2`. It has √2 less noise and a linear field gradient cancels exactly in the mean. The half-difference `d = |m_red − m_blue|/2` is a **disturbance meter**: near zero in a clean field, larger near steel. Firmware never combines: it sends raw readings tagged by end, so the protocol is identical in both topologies and sessions stay re-fusable ([§3](#-3-wire-protocol)).
- **Trust (0–1)** from: `|m_c|` within ±15 % of the learned field magnitude; the dip angle (angle between `m_c` and the filter's gravity) within ±8°; `d` below a threshold (start at max(2 µT, 5 % of `|B|`)); no overflow flag; `|ω|` below a gate (a timestamp error times a fast rotation would corrupt the reading). A single remaining end is used with a lower trust; with none, the filter runs gyro-only and the drift detector applies. Thresholds are tuned on real data.
- **Dip warning:** at high latitudes the field is steep (southern Finland: ~50 µT at ~73° dip, so only ~15 µT horizontal). Heading is then noisy, and a 1° tilt error becomes ~3.3° of heading error (`tan 73°`). So the magnetometer is used **against the filter's own tilt estimate**, never tilt-compensated from raw accelerometer data.
- **Floor versus practice height:** steel in the floor distorts the field most where the stick lies at floor-zero. The heading reference used for hold is therefore captured at **session-zero at practice height**; the floor-zero field is only a plausibility reference (magnitude, dip).
- **Automatic zeroing, in layers (D33):**

  | Layer                   | What is zeroed                                          | How                                                                                                                                                                                                                                                                                     | When                                       |
  | ----------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
  | L0 floor-zero (manual)  | `R_sb` / `R_sm` checks, first gyro offset, field sanity | The wizard of [§2.2](#22-body-frame-and-calibration); the "red points at shomen" confirmation stays manual.                                                                                                                                                                             | First run; redo after remounting           |
  | L1 level                | Roll and pitch                                          | Gravity from the accelerometers, continuously                                                                                                                                                                                                                                           | Always                                     |
  | L2 gyro bias            | Rate zero                                               | Stationary detection (≈3 °/s for 3 s) per end, seeded from floor-zero and the previous session, stored per stick                                                                                                                                                                        | Continuously and at every pause            |
  | L3 heading              | Yaw = 0 and the local field direction                   | Session-zero (click, or automatic after ~2 s still in the start pose when "Auto session-zero" is on) stores the yaw offset and the local field in the room frame; the magnetometer then holds it. If the field disagrees with floor-zero (`\|B\|`, dip), fall back to the manual click. | Each session; a re-zero marker mid-session |
  | L4 magnetic calibration | Hard-iron and soft-iron terms                           | Wizard once; "Refine from recent sessions" proposes a better fit when stored sessions have better coverage, applied only if the residual improves                                                                                                                                       | Wizard, or on suggestion                   |

- **Accuracy (targets to validate on hardware, H6; not guarantees):** roll and pitch unchanged. Yaw bounded instead of growing: sensor noise is under ~1°, and the large terms are the hard/soft-iron residual (1–3° after a good fit) and indoor disturbances (rebar, steel furniture), which the trust gate must reject. Target ≤3° typical and ≤5° at the 95th percentile in a clean dojo. Margins below ~2·σ_yaw (D11) are inside the noise, so the UI shows the yaw uncertainty ([§15.7.1](#1571-live-live)).

## 📡 3. Wire Protocol

All message types live in the **`shirotaru-proto`** crate (`no_std`, no allocator). They are serialised with **`postcard`** and framed with a **CRC-16**. The same crate is used by the firmware, by the host tests and, through `shirotaru-fusion`, by the app.

**Frame layout (every BLE and ESP-NOW payload):**

```
[proto_major: u8][proto_minor: u8][payload: postcard(Message)][crc16: u16 LE]
```

- `proto_major` / `proto_minor`: semantic wire version. The app refuses to connect to firmware with a different `proto_major` and shows an "update firmware" message. Minor bumps must remain backward-compatible for additive fields.
- `crc16`: **CRC-16/IBM-3740** (CCITT-FALSE: poly `0x1021`, init `0xFFFF`, no reflect, xorout `0x0000`, `crc::CRC_16_IBM_3740`), computed over `[proto_major, proto_minor, payload…]`. Any frame failing CRC is dropped and counted in diagnostics.
- **Timestamps and epochs:** all timestamps `t_us` are **`u64`** microseconds since gateway boot (never wraps during practice). Every `DeviceInfo` carries a monotonic **`boot_id: u32`** (incremented in RTC memory or flash on every wake/reboot); `seq` resets to 0 per end on boot, and the app resets its cumulative ACK state whenever `boot_id` changes.
- **Magnetometer samples:** `MagPacket.samples` is a `heapless::Vec<[i16; 3], 8>`. The magnetometer has its own packet because its rate (50 Hz) differs from the IMU's and combining both in one packet would exceed the ≤170 B cap. Minor protocol bump; an app that does not know `MagPacket` ignores it.
- **Bounded sample vectors:** `ImuPacket.samples` is a `heapless::Vec<[i16; 6], 12>` (order `[gx, gy, gz, ax, ay, az]`), capping payload size at ≤ 170 B so it always fits within ESP-NOW (250 B) and BLE ATT MTU 247 without fragmentation.

| Message        | Direction                                                     | Content                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| -------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `DeviceInfo`   | gateway → app, on connect (and on follower join in `paired`)  | `proto_major`, `proto_minor`, firmware version, `boot_id` (`u32`), **topology** (`single` / `paired`), fitted optional pins (battery sense, follower wake), stick ID, gateway MAC (plus optional follower MAC & firmware version in `paired`), IMU part per end (`WHO_AM_I`), magnetometer part per end (`qmc5883l` / `hmc5883l` / `none` / `unsupported`), IMU and magnetometer ODR, full-scale ranges, I²C switch fitted, ring-buffer capacity |
| `ImuPacket`    | gateway → app (`paired`: also follower → master over ESP-NOW) | **end** (`red`/`blue`), `seq` (`u32`, per end, shared with `MagPacket`), `t_us` (`u64`, first sample in gateway µs timebase), `odr_hz_x100` (`u16`, estimated actual ODR), sync-quality flag (`ok` / `degraded`, always `ok` in `single`), clipping bitmask (`u8`, accel/gyro full-scale), N ≤ 12 × `[i16; 6]` raw samples                                                                                                                       |
| `MagPacket`    | gateway → app (`paired`: also follower → master over ESP-NOW) | **end** (`red`/`blue`), `seq` (`u32`, **the same per-end counter as `ImuPacket`**, so `Ack` and `Gap` need no change), `t_us` (`u64`, first sample in gateway µs timebase), `odr_hz_x100` (`u16`), status bitmask (`u8`: sample overflow, skipped sample), N ≤ 8 × `[i16; 3]` raw samples `[mx, my, mz]` (≈75 B per frame, ~5 samples per 100 ms at 50 Hz)                                                                                       |
| `ButtonEvent`  | gateway → app                                                 | `press_start` / `press_end`, `t_us` (`u64`) in the gateway's timebase, `seq` (`u32`)                                                                                                                                                                                                                                                                                                                                                             |
| `Battery`      | gateway → app, on connect and every 30 s                      | millivolts (`u16`) and estimated state of charge % (`u8`), or `unknown` when the battery pin is left out; charging flag if the hardware supports it                                                                                                                                                                                                                                                                                              |
| `Diagnostics`  | gateway → app, every 5 s (or on reconnect)                    | per-end I²C bus error counter (`u32`), per-end magnetometer bus-error, skipped-sample and overflow counters (`u32`), FIFO overrun counter (`u32`), dropped-packet counter (`u32`), gateway ring-buffer high-water mark %, and (`paired`) sync residual in µs (`i32`) and missed-beacon count (`u32`)                                                                                                                                             |
| `SyncBeacon`   | **`paired` only**: master → follower (ESP-NOW broadcast)      | stick ID, master `t_us` (`u64`), beacon counter (`u32`), sleep flag                                                                                                                                                                                                                                                                                                                                                                              |
| `FollowerInfo` | **`paired` only**: follower → master (ESP-NOW unicast)        | stick ID, follower MAC, follower firmware version, blue IMU `WHO_AM_I`, fitted wake pin flag; sent on first beacon lock and every 10 s so the master can populate `DeviceInfo` even if the follower boots after phone connect                                                                                                                                                                                                                    |
| `Ack`          | app → gateway (GATT write)                                    | `boot_id` (`u32`), per end: highest contiguous `seq` (`u32`) received (cumulative ACK; one counter per end, shared by `ImuPacket` and `MagPacket`)                                                                                                                                                                                                                                                                                               |
| `PowerNotice`  | gateway → app, just before deep sleep (GATT indicate)         | reason (`no_motion`), so the app ends the session cleanly instead of raising a link-lost warning                                                                                                                                                                                                                                                                                                                                                 |
| `Gap`          | gateway → app                                                 | per end: `seq` range (`start_seq..=end_seq`) lost to ring-buffer overflow                                                                                                                                                                                                                                                                                                                                                                        |

### 3.1 Sizing

- **Sample rate: IMU 104 Hz, magnetometer 50 Hz.** The LSM6DS3 output data rates are 12.5/26/52/104/208… Hz; it has no 100 Hz setting. Each IMU FIFO is polled every ~50 ms, so no interrupt pins are needed. Each sample's timestamp is reconstructed from the FIFO-drain time and the fixed ODR, then the IMU clock is checked against the MCU clock. The magnetometer (QMC5883L ODR 10/50/100/200 Hz; the HMC5883L tops out at 75 Hz) has **no FIFO**, so it is polled every 10 ms (2× its ODR) and only new samples are kept. 50 Hz is plenty for a slow heading correction.
- **Packet ≈ 100 ms** (about 10 samples × 12 B = 120 B plus header). This fits the ESP-NOW 250 B payload and a BLE ATT MTU of 247 without fragmentation, and keeps live and drill latency near 100 ms.
- **Throughput:** 2 IMUs × 104 Hz × 12 B + 2 magnetometers × 50 Hz × 6 B ≈ 2.5 + 0.6 ≈ 3.1 KB/s plus overhead, in both topologies. That is well within BLE with Data Length Extension on a 2M or 1M PHY.
- **Ring buffer ≥15 s per end** (≈19 KB IMU + ≈4.5 KB magnetometer ≈ 23 KB per end). The gateway holds both ends (≈46 KB of the C3's ~400 KB SRAM); in `paired` the follower also holds ≥15 s of its own data. The buffer must be larger than the **10 s ACK timeout** (decision Q1), so the user is warned before any data is lost.
- **`single` bus load (estimate, confirmed in the Phase 1 spike):** each FIFO is read at 104 Hz × 12 B ≈ 1.25 KB/s (≈2.5 KB/s for both); two magnetometer polls every 10 ms (one 7-byte burst each) plus channel selects add about as much again. That is roughly 50 % of a 100 kHz I²C bus and roughly 13 % at 400 kHz, which the switch-isolated branches allow ([§1.1](#11-bill-of-materials-per-stick)).

### 3.2 Reliability rules (decision Q1)

- The app sends a **cumulative ACK** roughly every 500 ms. The gateway frees buffered packets up to the ACKed `seq` and, after a reconnect, re-sends from the first unacknowledged `seq`.
- `paired`: follower → master relies on ESP-NOW's MAC-layer acknowledgement plus `seq`. The follower re-sends from its own buffer until the master has the data.
- **10 s without progress** triggers a matching banner and warning clip ([§8](#-8-audio-clip-catalogue)): `link_stalled` for the phone–gateway link, or `follower_stalled` for missing blue-end data in `paired` while the phone link is healthy. If the phone link is stalled, play only `link_stalled`; the app cannot determine whether the follower is also missing. The firmware keeps sampling and buffering throughout; button presses never interrupt the sample stream.
- If the buffer still overflows, the gateway sends a `Gap` message. Gaps are stored with the session and shown in charts and the replay as hatched regions.
- **Phone link loss during recording:** warn after 10 s as above, but keep the session open for **30 s from last data progress**. If the gateway reconnects within that window with the same `boot_id`, continue in the same session, recover unacknowledged packets, and mark unrecoverable samples as gaps. If the grace period expires or the gateway reports a different `boot_id`, save the session as interrupted. Reconnecting later can restore the connection, but never restarts the recording.
- **Follower loss with a healthy phone link (`paired`):** keep recording the red end in the same session without applying the phone-link grace deadline. Warn after 10 s without follower data, recover buffered blue-end data when possible, and mark unrecoverable intervals as blue-end gaps. This does not decide which coaching cues remain available during the gap.

### 3.3 Time synchronisation

- **`single`:** both ends' IMUs and magnetometers are timestamped by the same MCU clock, so no inter-board sync is needed. Each sensor's internal ODR oscillator still differs slightly from nominal, so the firmware estimates each FIFO's and each magnetometer's actual rate from the MCU clock (as in [§3.1](#31-sizing)). For the magnetometer the same estimator turns the jittery 10 ms poll instants into uniform timestamps (shifted by half the averaging window).
- **`paired`:**
  - The master broadcasts a `SyncBeacon` every **1 s**.
  - The follower estimates **offset and skew** (linear fit over the last ~10 beacons) and maps its local timestamps into the master's timebase. Crystal drift (±10–20 ppm) adds up to tens of µs per second, so offset-only correction is not enough over a long kata.
  - The follower sets `sync-quality = degraded` if it has missed beacons for more than 5 s. The app shows a sync warning on the live screen.
  - **Target residual error < 1 ms**, an order of magnitude below the 9.6 ms sample period.

### 3.4 Button semantics

The firmware debounces (20–50 ms) and emits **only `press_start` and `press_end`**. **Click and long press are both derived in the app** from the duration between them, with thresholds in app settings (e.g. click < 600 ms ≤ long press).

**Accidental presses.** The button sits in a small recessed hole, so it is hard to press by accident. The app also ignores stray presses by definition: firmware drops bounces shorter than the debounce time, a click outside the setup, reset and session dialogs and outside stopping a recording does nothing, and only a long press acts everywhere.

### 3.5 BLE GATT profile, advertising and bonding

All UUIDs are custom 128-bit constants defined in `shirotaru-proto` (derived from a fixed Shirotaru base UUID, e.g. `7a3c0001-5b10-4c9e-9a42-736869726f74` for the service and `…0002`–`…0005` for its characteristics).

| Characteristic    | Properties             | Messages carried                                                                   |
| ----------------- | ---------------------- | ---------------------------------------------------------------------------------- |
| `DeviceInfo`      | Read, Notify           | `DeviceInfo` (read on connect; notified again if follower joins later in `paired`) |
| `TelemetryStream` | Notify                 | `ImuPacket`, `MagPacket`, `ButtonEvent`, `Battery`, `Diagnostics`, `Gap`           |
| `Control`         | Indicate               | `PowerNotice` (indication gives link-layer confirmation before deep sleep)         |
| `Ack`             | Write Without Response | `Ack` (sent every ~500 ms; Write Without Response avoids blocking the ATT queue)   |

- **Advertising:** includes the 128-bit Shirotaru Service UUID in the primary advertising packet and the local name `shirotaru-<id>` in the scan response. Advertising the Service UUID is required for iOS CoreBluetooth background scanning and reconnection.
- **Connection parameters & MTU:** gateway requests connection interval **15–30 ms**, peripheral latency `0`, supervision timeout **4 s**, and Data Length Extension (DLE). Target ATT MTU is **247 B** (minimum supported: **185 B**; if a phone negotiates < 185 B, firmware reduces `ImuPacket` batch size from 10 to 5 samples so frames still fit without fragmentation).
- **BLE bonding (Just Works):** the gateway requires **encrypted, bonded** access (LE Secure Connections Just Works, no MITM) on all characteristics so nearby phones in a dojo cannot hijack the stick.
  - The gateway stores bond keys (LTK / IRK / peer address) in internal flash (a dedicated NVS/storage sector outside the app image) using `trouble-host` security + `esp-storage`.
  - **Bond reset:** holding the stick button for **≥ 5 s during power-on or wake** clears stored bonds and enters open pairing advertising (indicated in `DeviceInfo` / LED if fitted). This lets the user pair a new phone without reflashing.

### 3.6 ESP-NOW transport rules (`paired`)

- **Channel:** fixed compile-time Wi-Fi channel (default channel 1, configurable via `SHIROTARU_ESPNOW_CHANNEL`), so master and follower find each other immediately without scanning.
- **Buffering ownership:** the follower buffers its own `ImuPacket`s in its ≥ 15 s ring buffer and frees each packet as soon as **ESP-NOW MAC-layer ACK** succeeds. Once received, the master stores both red and blue packets in its gateway ring buffer until the phone's cumulative `Ack` arrives.
- **Retry & backoff:** on ESP-NOW send failure, the follower retries the oldest unacknowledged packet with short bounded backoff (e.g. 5 ms → 15 ms → 50 ms) while continuing to sample its FIFO. If the follower's own ring buffer overflows, it emits a `Gap` frame to the master on recovery.
- **Follower discovery:** the follower learns the master's MAC from the first `SyncBeacon` matching `SHIROTARU_STICK_ID` and immediately sends `FollowerInfo`. If the follower joins after a phone is already connected, the master updates `DeviceInfo` and sends a `DeviceInfo` notification to the phone.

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

- The only colours are the **red and blue stick ends**, and they mean only "which end". In charts, **end identity = red/blue** and **axis identity = line style** (solid X, dashed Y, dotted Z, thick magnitude). Every series is legible against `surfaceRaised`; `divider` grey is never used as a series colour (it fails contrast). Status banners (drift, link loss, low battery) use `onSurface` text with an icon, not a new colour.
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

- The crate cannot be called `core`, because that clashes with Rust's built-in `core` crate. The `no_std` / `std` split above keeps the wire types in a crate the firmware can use.
- The ESP32-C3 is RISC-V, so **stable Rust with the `riscv32imc-unknown-none-elf` target** is enough. The Xtensa `esp` toolchain and `espup` are not needed. The firmware stays a separate workspace only because of its target-specific `.cargo/config.toml`.
- **Pin everything.** Commit `Cargo.lock` (both workspaces) and `pubspec.lock`. Pin Flutter in `.fvmrc` (CI reads the same version). Pin every GitHub Action to a **commit SHA**, and pin `flutter_rust_bridge_codegen` to the same version as the runtime crate. CI runs `cargo … --locked` and `flutter pub get --enforce-lockfile`.

**Done when:** an empty app builds for Android, iOS and Web; `cargo test` passes on the host; all three firmware variants build for the C3, and building with zero or two topology features fails; CI is green.

### Phase 1 — Firmware: sampling, sync, buffering, BLE (3–4 weeks)

Start with `topology-single`. It has the fewest moving parts (no ESP-NOW, no sync) and needs only one ESP. Then add the paired variants.

0. **Power bring-up (both topologies, before any firmware work).** Build the power path from [§1.1.1](#111-protection-and-passive-components). Using a current-limited bench supply, check the 3V3 rail at every board under radio transmit load (no brown-out reset), check reverse-polarity protection with a deliberately reversed connector, and confirm that USB plugged in together with the battery does not back-feed. Only then connect the battery.
1. **Long-bus and switch spike (`single`).** With the ESP at 75 cm from the blue tip, build ESP → I²C switch → both full-length branch cables (~104 cm red, ~72 cm blue), each carrying an IMU and a magnetometer (with the series resistors, pull-ups and decoupling from §1.1.1). Read both IMUs at 104 Hz and both magnetometers at 50 Hz (polled every 10 ms) for 30 minutes at **400 kHz and at 100 kHz**. Count CRC/NACK errors, FIFO overruns and skipped magnetometer samples; measure the bus load. Short one branch on purpose: the other must keep running, and the switch `RESET` (if fitted) must clear the fault. Record the chosen bus speed and the GPIO mapping.
   - **Chip detect:** probe 0x0D (QMC5883L: chip-ID register 13 reads `0xFF`) and 0x1E (HMC5883L: ID registers read `H`,`4`,`3`) on each branch; record which chip each module carries.
   - **Field-quality check (H5):** with the sensor pairs glued in place, log the magnetometers with BLE idle, with BLE streaming, and with the supply wires moved. Any change is a current-induced field and tells how far wires must stay from the tips.
2. **Coexistence spike (`paired`).** Run ESP-NOW receive and a BLE GATT peripheral at the same time on the C3 at the target data rate. Stack: `esp-hal`, `esp-radio` (formerly `esp-wifi`) for ESP-NOW and the BLE controller (with its `coex` feature), `trouble-host` for GATT, `esp-rtos` + `embassy` for async. Versions and the compatibility constraint are in [§14.1](#141-firmware-firmware-riscv32imc-unknown-none-elf). Measure packet loss and latency. If it is not acceptable, `single` remains the supported topology and `paired` is deferred.
3. **Topology selection:** Cargo features with a `compile_error!` guard for exactly one, plus `SHIROTARU_STICK_ID` for the paired variants. Topology-specific code stays in the binary (task wiring); `shirotaru-fw-logic` stays topology-agnostic.
4. **Sampling:** LSM6DS3 FIFO at 104 Hz, polled every ~50 ms (both IMUs on one ESP in `single`), raw `i16` values, no floats, `WHO_AM_I` check for DS3/TR-C. Magnetometers at 50 Hz polled every 10 ms (no FIFO), raw `i16` values, chip detect for QMC5883L/HMC5883L; a missing or unsupported magnetometer is reported in `DeviceInfo` and the stick runs gyro-only.
5. **Sync (`paired`):** beacon with stick ID and an offset+skew estimator (logic in `shirotaru-fw-logic`).
6. **Buffering and ACK window:** ≥15 s ring buffer, cumulative ACK, `Gap` reporting.
7. **Button:** debounce, `press_start`/`press_end` only.
8. **Battery:** ADC on the gateway, `Battery` message on connect and every 30 s (decision Q7); `unknown` when the battery pin is left out.
9. **Power: implement ESP32-C3 deep sleep in firmware for both topologies.**
   - **Separate idle and recording stillness timeouts (C3)**, both defaulting to **1 minute** in firmware. The app can shorten or lengthen each independently in Settings › Stick. The gateway persists the values and reports the applied settings to the app. A still detector in `shirotaru-fw-logic` works on raw counts: gyroscope norm below ~3 °/s and accelerometer norm within ±0.05 g of 1 g on every IMU.
   - The gateway uses the app's recording state to select the timeout. On phone disconnect, it retains that state for recovery for up to 30 s from the last acknowledged data progress, then falls back to the idle timeout. Recording state does not survive a gateway reboot.
   - On timeout, the gateway attempts `PowerNotice(no_motion)` with a bounded wait when connected. On receiving it, the app ends and saves any active session and plays the `stick_sleeping` clip. The paired master also signals sleep to its follower. The firmware then stops sampling and streaming, sets the magnetometers to standby, and powers down the IMUs except for any accelerometer needed for follower motion wake. Enter the ESP32-C3's actual low-power deep-sleep mode, not a task delay or an advertising pause.
   - **Gateway wakes only on the button** (a GPIO0–5 deep-sleep wake source, [§1.1.2](#112-pin-requirements)). On wake, initialise peripherals and radios, start a new `boot_id` and packet sequence, restore the saved timers and BLE bonds, and wait for button release before emitting new button events. Wake never resumes an old recording.
   - **Paired follower:** enter deep sleep on the master's sleep flag or after 10 s without beacons. If wired for INT1 wake, keep the accelerometer in low-power motion-detection mode and power down the other sensing functions. Without INT1, use a ~2 s timer to wake briefly and listen for the master. Rejoin and resynchronise before forwarding new samples.
10. **Firmware updates:** flashing over USB-C with `espflash` is enough for now; version and topology reported in `DeviceInfo`.

#### Firmware software architecture (`firmware/` and `shirotaru-fw-logic`)

- **Embassy task topology & channels:**
  - `imu_poll_task` (every 50 ms): drains IMU FIFO(s), reconstructs timestamps via `shirotaru-fw-logic`, detects clipping, pushes `ImuPacket` to `PACKET_CH` (`Channel<_, 8>`).
  - `mag_poll_task` (every 10 ms): selects the branch through the `MuxedI2c` wrapper (`single`), reads the 7-byte data+status burst from each magnetometer, keeps only samples with `DRDY` set, counts overflow and skipped samples, turns poll instants into uniform timestamps with the shared estimator, and pushes `MagPacket` (same per-end `seq` counter as `ImuPacket`) to `PACKET_CH`. Standby before deep sleep.
  - `button_task` (edge interrupt + debounce timer): emits `ButtonEvent` to `EVENT_CH` (`Channel<_, 8>`). At boot/wake, if the button is already held, wait for release before arming events (suppressing spurious wake presses); if held ≥ 5 s at boot, clear BLE bonds ([§3.5](#35-ble-gatt-profile-advertising-and-bonding)).
  - `battery_task` (gateway only, every 30 s + on connect): reads calibrated ADC1 (eFuse calibration) averaged over 16 samples outside radio bursts, maps mV to SoC % via a piecewise-linear 1S LiPo curve (3.0–4.2 V) with hysteresis to avoid radio-droop false warnings.
  - `tx_buffer_task` (gateway): owns the static ≥ 15 s ring buffers (red + blue), handles cumulative `Ack`, emits `Gap` on overflow, feeds `TelemetryStream` notifications, and emits `Diagnostics` every 5 s.
  - `ble_task` (gateway): runs `trouble-host` GATT peripheral, bonding/NVS storage, advertising (`shirotaru-<id>` + Service UUID), and `Control` indications.
  - `espnow_task` (`paired` only): master broadcasts `SyncBeacon` every 1 s and forwards received follower `ImuPacket` / `FollowerInfo` to `tx_buffer_task`; follower tracks beacons, sends `FollowerInfo`, and transmits buffered packets with bounded retry.
  - `power_task`: owns the transition from active to deep sleep. It uses the host-testable still detector and timeout policy in `shirotaru-fw-logic`, coordinates the gateway indication (up to 500 ms when connected) and sensor/radio shutdown, and calls the ESP32-C3 sleep API with the role-specific wake source. The boot path starts the new epoch, as specified in §3.
- **SRAM & heap budget (~400 KB C3 SRAM):** `esp-alloc` heap capped at **72 KB** (`single`) / **96 KB** (`paired-master`, BLE + ESP-NOW coex) exclusively for `esp-radio`; application code performs zero heap allocations. Static ring buffers: ~46 KB total on gateway (~23 KB per end: ~19 KB IMU + ~4.5 KB magnetometer), ~23 KB on follower. Remaining SRAM covers `trouble-host` buffers, Embassy task arenas, and stack. Verify peak usage with `esp-alloc` stats and stack-watermark checks in Phase 1.
- **LSM6DS3 / LSM6DS3TR-C driver & FIFO contract:**
  - Verify `WHO_AM_I` (`0x69` DS3, `0x6A` TR-C). Set `CTRL3_C` (`BDU = 1`, `IF_INC = 1`), gyro+accel 104 Hz continuous FIFO mode. Account for DS3 vs TR-C register differences (FIFO status word mask, wake-up duration/threshold registers) behind `ImuChip` enum.
  - Read `FIFO_STATUS3/4` (`FIFO_PATTERN`) before draining; if misaligned (not on gyro X word 0), discard up to 5 words to realign and increment the FIFO overrun counter.
  - **Bus error recovery:** on I²C NACK/timeout, run a 9-clock SCL bus-clear sequence, retry once, increment the per-end bus error counter, and re-initialise the IMU after 5 consecutive failures.
- **Magnetometer drivers and switch wrapper (`firmware/`, behind `MagRead`):** one small async register driver per chip, selected at boot by chip detect (`enum MagChip { Qmc5883l, Hmc5883l }`).
  - **QMC5883L:** continuous mode only (no single-shot mode, no FIFO); set/reset period register, ODR 50 Hz, range ±2 G (±8 G if the calibration wizard reports overflow), oversampling per the datasheet; data is little-endian X, Y, Z; flags `DRDY`, `OVL` and data-skip. To verify against the module's datasheet in this phase: sensitivity (12000 LSB/G at ±2 G expected), the data-skip bit, and the axis directions relative to the LSM6DS3 (H1).
  - **HMC5883L:** continuous mode at 75 Hz, 12-bit, output register order **X, Z, Y**, `DRDY` in the status register.
  - **`MuxedI2c`** (~30 lines, implements `embedded_hal_async::i2c::I2c`): writes the switch's control byte only when the channel changes, then forwards the transaction. The `xca9548a` crate documents the register but is blocking-only, so it is a reference only ([§14.1](#141-firmware-firmware-riscv32imc-unknown-none-elf)).
  - Bus recovery as for the IMU: 9-clock SCL clear, retry once, per-end magnetometer error counter, re-initialise after 5 consecutive failures; pulse the switch `RESET` if fitted.
- **ODR-to-MCU timestamp estimator (`shirotaru-fw-logic`):** tracks `(sample_index, drain_instant_us)` over a bounded sliding window (e.g. last 20 drains ≈ 1 s) using integer/fixed-point linear regression to estimate the actual IMU or magnetometer ODR (`odr_hz_x100`) and anchor each packet's first-sample `t_us` to the MCU clock without float drift. For the magnetometer, `sample_index` counts only polls with `DRDY` set, and a data-skip flag resets the window. Resets cleanly on FIFO overrun.
- **Watchdog & fault isolation:** enable the ESP32-C3 hardware watchdog (MWDT, 5 s timeout) fed by `imu_poll_task`, `mag_poll_task` and `tx_buffer_task` via a heartbeat bitmask; a hung bus or stuck radio resets the board cleanly, increments `boot_id`, and reconnects.
- **Board abstraction & logging:** isolate all GPIO assignments and the sensor bus layout (switch channels or per-board bus) in `firmware/src/board.rs` behind Cargo features so task code never hard-codes pin numbers. Configure `esp-println` over USB-Serial-JTAG to **drop logs when no host is attached** (non-blocking) so unplugged battery operation never stalls on a full JTAG TX buffer.

**Done when** (per topology):

- **Both:** a 30-minute host-logged capture shows no gaps over a stable link; a 10 s link interruption recovers without loss; button events arrive in the gateway's timebase.
- **`single`:** zero bus errors on both branch cables at the chosen bus speed, and one shorted branch does not disturb the other.
- **Both:** the magnetometers report chip and range in `DeviceInfo`, deliver 50 Hz with no skipped samples during BLE streaming, and the field-quality check (H5) is recorded.
- **Both:** verify the default one-minute timeout, distinct configured idle and recording timeouts, motion resetting the stillness timer, and persistence across wake. Measure the complete stick's deep-sleep current against its active current. Confirm button wake starts a new epoch without a stray click; in `paired`, verify the follower sleeps, wakes through its fitted wake source, and resynchronises.
- **Both:** the selected protected cell runs the complete stick for **at least 2 hours continuously** at full sampling rates and normal BLE traffic, with ESP-NOW active in `paired`. Start from a full charge, keep the stick active throughout (no deep sleep), use no USB power, and verify no brown-out resets or loss of sampling or streaming due to the power supply. Record battery-side average/peak current, voltage under load, and cell capacity for each topology.
- **`paired`:** sync residual < 1 ms, and a second stick with a different ID nearby does not interfere.

### Phase 2 — Rust core: fusion and analysis primitives (4–5 weeks)

- **Magnetic calibration** (per end, per stick): hard-iron `h` and soft-iron `S` from a rotation sweep, using the **`magcal`** crate (`no_std`, takes raw `[i16; 3]`, sphere / axis-aligned / full-ellipsoid tiers, model `corrected = S·(raw − h)`). Quality metrics are computed in-house: direction coverage (≥20 of 26 sphere bins), residual spread of `|m'|` (<5 %), soft-iron condition number. The **axis check** picks the magnetometer-to-body mapping `R_sm` from the 24 proper axis permutations that minimises the variance of the field-to-gravity angle ([§2.5](#25-magnetometers-and-heading-hold)). Per-end offsets and matrices are stored per stick and snapshotted into every session.
- **Combined field** (the two tips as one reading, [§2.5](#25-magnetometers-and-heading-hold)): calibrate each end, rotate into the body frame with `R_sm`, resample both ends onto the fusion grid, then `m_c = (m_red + m_blue)/2`, disturbance `d = |m_red − m_blue|/2`, and a trust score (field magnitude, dip angle against the filter's gravity, `d`, overflow, `|ω|` gate). Output `MagCombined { t_us, m_c, d, mode: both|red|blue, trust, clipped }`. A single remaining end is used with lower trust; none means gyro-only.
- **Fusion:** a rigid-body orientation filter returning `(t_us, UnitQuaternion)` at 104 Hz, fed with the **centre quantities** of both ends:
  - Resample/pair red and blue body-frame readings onto the uniform 104 Hz grid; the magnetometer correction is applied whenever a combined reading exists (~every 20 ms).
  - **Prediction:** integrate the average body-frame angular rate `ω = (ω_red − b_red + ω_blue − b_blue) / 2` (same rigid-body rotation, √2 lower noise), where `b_end` is the per-end gyro bias from the bias estimator below.
  - **Gravity correction:** use centre specific force `f_centre = (f_red + f_blue) / 2` (tangential and centripetal lever-arm terms cancel at ±88 cm). Gate the accelerometer correction weight smoothly to zero when `||f_centre| − g| > 0.15 g` or `|ω| > 200 °/s`, so rapid thrusts and strikes do not pull pitch/roll off vertical.
  - **Heading correction (D32):** `m_c` corrects **yaw only**, against the filter's own tilt estimate, with its gain scaled by trust and reduced at high `|ω|`. When trust is low, the update runs without the magnetometer.
  - **Filter spike (before building the rest): three candidates on the same synthetic ground truth below.** Each takes the same centre quantities and our gates (disagreement `d`, field magnitude, dip angle, `|ω|`, clip) in front of it.
    - **A. [`fusion-ahrs`](https://crates.io/crates/fusion-ahrs) 1.0.1:** `no_std`, `nalgebra-0_35`, magnetic and acceleration rejection with recovery, startup ramp, `update_no_magnetometer`. It uses the NWU convention, which equals our room frame (X forward, Y left, Z up) with "north" := shomen, so the shomen heading is a stored yaw offset. Complementary filter; yaw uncertainty must come from our drift detector.
    - **B. In-house Mahony MARG:** the smallest option, full control of the gates and gains. Same limit as A on uncertainty.
    - **C. In-house error-state Kalman filter (ESKF).** State: attitude error (3) plus one gyro bias per end (3 + 3) = 9 states, propagated with the bias-corrected gyro rates at 104 Hz (the red and blue gyros enter as separate measurements of the same rigid-body rotation, each with its own noise). Measurements: gravity direction from `f_centre` (noise inflated with `||f| − g|` and `|ω|`) and the combined field `m_c` against the field vector stored at session-zero (noise from `d` and trust). Gating by the innovation (Mahalanobis test) in addition to our gates. Why it may be worth it: it produces `σ_yaw` from its covariance instead of a separate drift detector; it estimates gyro bias continuously, even during motion; and its measurement Jacobian handles the steep dip (the field constrains tilt more than yaw at ~73°) without the yaw-only restriction of D32, which stays the default until tested. Costs: process and measurement noise tuning on real data, and good initialisation. A 9×9 filter at 104 Hz is trivial for `nalgebra` on the phone; the firmware is unaffected.
    - **Selection rule:** pick the **simplest** candidate that meets the done-when targets below (yaw error, disturbance excursion and recovery). Choose C over A or B only if it meets a target they miss, or if its `σ_yaw` is clearly better calibrated against the ground truth (the fraction of time the true error lies within 2σ is near 95 %). Delete the losers.
    - **Libraries for C:** see [§14.2](#142-app-rust-core-shirotaru-fusion-apprust); no crate provides a ready-made attitude ESKF with magnetometer and per-end gyro-bias states, so the model is written in-house on `nalgebra` 0.35, with `minikalman` and the ESKF structure of `eskf` as references.
  - Floor-zero supplies the body-to-room rotation; session-zero sets yaw = 0 and stores the local field in the room frame.
- **Gyro bias and yaw drift (decisions Q2, D33):** the **bias estimator** (`fusion-ahrs::Bias` or equivalent: stationary detection, e.g. ≤3 °/s for 3 s) runs **per end**, is seeded from floor-zero and the previous session, and is stored per stick. A **drift detector** runs alongside fusion:
  - Still windows (`|ω| < 1.5 °/s` and `||f_centre| − g| < 0.05 g` for ≥ 300 ms) feed the bias estimator.
  - Integrates a yaw uncertainty bound `σ_yaw` from nominal gyro bias instability + elapsed time since the last trusted magnetic correction or session-zero + accumulated red/blue disagreement `|ω_red − ω_blue|`. While the magnetometer is trusted, `σ_yaw` stays bounded by the heading error.
  - Raises `MagDisturbed { since, d }` when trust drops (non-blocking, clears itself), and `DriftSuspected { estimated_deg }` only when `σ_yaw` exceeds the threshold (default 5°) because the magnetometer has been untrusted or absent. Both reset on `re_zero`. The app shows a **non-blocking banner that opens the reset view** for drift.
  - **Unreliable heading is warning-only:** when a pose is still available, recording, scoring and practice cues continue unchanged. Store degraded-heading intervals for review and indicate that the affected scores may be less reliable. Brief magnetic disturbance without excessive yaw uncertainty does not change scoring either.
  - **Missing IMU data is not a heading warning:** live coaching requires fresh IMU data from both ends. If either stream is missing, keep recording available data but pause live scoring and practice cues. Show that tracking is unavailable rather than scoring a stale pose. Resume coaching when fresh two-end poses are available again. This does not change the single-magnetometer fallback.
- **Synthetic test data (generated with a known trajectory):** adds hard-iron and soft-iron per end, noise, a random-walk gyro bias (≈0.1 °/s), and a 20 s magnetic disturbance window, so the filter, the trust gate, the calibration and the drift detector are all tested against ground truth.
- **Error, margin and cue logic:** the [§2.4](#24-thrust-angle-per-plane-error-and-accuracy) per-plane errors, the `margin_deg` / accuracy function, and the cue-interval mapping.
- **Time-warp model (Kata mode):** monotonic piecewise-linear segment list `Vec<WarpSegment { t_ref_start_us, t_ref_end_us, speed: f32, margin_pct: Option<u8> }>` covering `0..=ref_duration_us` with `speed ∈ [0.5, 2.0]` and no gaps or overlaps. Provides O(log K) forward (`t_warped → t_ref`) and inverse (`t_ref → t_warped`) evaluation, knot insert/move/delete/reset operations, and versioned JSON serialisation shared by `timing_draft` and `timing_snapshot`.
- **Downsampling:** **LTTB** for 2D time series (it is a 1-D algorithm). For the 3D trail, use time-uniform decimation or Ramer–Douglas–Peucker in 3D. The target is at most a few thousand points per visible window.
- **Combined tips (D24, [§15.7.5](#1575-charts-charts)):** merges both IMUs, and both magnetometers, into stick-level series for the charts.
  1. Resample both ends onto one uniform 104 Hz grid in the gateway timebase (linear interpolation; the two FIFOs never sample at exactly the same instants, in either topology).
  2. Rotate each sample into the body frame with its `R_sb`.
  3. **Centre specific force** = (f_red + f_blue) / 2. For a rigid body, f at r = f_centre + α × r + ω × (ω × r). The IMUs sit at r = ±88 cm on X, so the tangential and centripetal terms cancel exactly in the mean. Mounting tolerance leaves a small residual, which the tests bound.
  4. **Angular rate** = (ω_red + ω_blue) / 2; **disagreement** = |ω_red − ω_blue|.
  5. **Movement (linear acceleration)** = R_room · f_centre − g, using the fused orientation.
  6. **Angular acceleration** = derivative of the combined angular rate after a zero-phase low-pass filter (cut-off a setting, default ~15 Hz).
  7. **Magnetic field:** `stick.mag_si` = the combined field `m_c` (µT, body frame), plus disagreement `d`, dip angle and trust (see Combined field above). There is no rotation term to cancel for the magnetometer.
  8. A combined sample exists only where both ends have data; a clipped input marks the output as clipped (the magnetometer falls back to a single end with lower trust instead of producing a gap).
  - Computed once per session after fusion and cached with the fused series; LTTB then runs per viewport like any other series.
- **CSV (decision Q10):** export and **import** with the schema in [§7](#-7-data-layer-and-export). Round-trip tested. Optional zip using the `zip` crate, so zipping also works on web.
  - **Import edge cases:** a v1 file (no magnetometer columns) imports as a gyro-only session. Plain CSV without `…_meta.json` gets a new UUID v4, uses the calibrated body-frame SI columns as-is (or standard ±16 g / ±2000 dps / ±2 G ranges for raw-only data), and uses fallback calibration for approximate replay. Do not invent original calibration, lineage or comparison scores. Malformed rows are rejected with a typed line-numbered error; non-monotonic timestamps trigger an explicit validation error; parsing runs in streaming chunks so large files do not exhaust WASM memory on web.
- **WASM:** `shirotaru-fusion` must compile to `wasm32-unknown-unknown` for the web build.

#### FFI bridge contract (`app/rust` via `flutter_rust_bridge`)

All Rust ↔ Dart crossings use typed `thiserror` error enums (`BridgeError`) and opaque handles so large time-series arrays stay in Rust memory rather than being copied across FFI on every gesture:

- **`LiveSessionHandle`** (opaque, synchronous FFI for per-packet latency):
  - `LiveSessionHandle::new(device_info, floor_zero_quat, mag_cal, gyro_offsets, drill_or_kata_config) -> Result<Self>`
  - `push_frame(&mut self, raw_bytes: Vec<u8>) -> Result<LiveStepResult>` — validates CRC, decodes `shirotaru-proto` frame, handles `ImuPacket` and `MagPacket`, updates fusion & drift detector, evaluates drill/kata per-plane error & cue interval, and returns latest pose, events (`ButtonEvent`, `Battery`, `Diagnostics`, `Gap`, `PowerNotice`, `DriftSuspected`, `MagDisturbed`), and cue command. The pose carries `yaw_sigma` and `heading_source` (`magnetic` / `gyro_only`).
  - `mark_session_zero(&mut self)` / `mark_rezero(&mut self)` — sets yaw = 0, stores the local field and yaw offset, resets the drift accumulator, returns marker record to append to the binary session file.
  - `check_floor_zero(samples) -> FloorZeroCheckResult` — evaluates the five §2.2 acceptance checks with exact failure reasons and angles.
  - `fit_mag_calibration(samples) -> MagCalResult` and `check_mag(samples) -> MagCheckResult` — fit and quality of the magnetic calibration (coverage, spread, overflow, axis check) for the `/stick/mag-cal` wizard.
- **`AnalyzedSessionHandle`** (opaque, async open / sync viewport queries):
  - `open_session(raw_bytes: Vec<u8>, meta_json: String) -> Result<AnalyzedSessionHandle>` (async) — decodes binary session, runs fusion and combined-tips calculation (including the combined magnetic field) **once**, caches dense 104 Hz arrays (and the 50 Hz magnetometer series) in Rust.
  - `query_series_window(&self, keys: Vec<SeriesKey>, frame: Frame, from_s: f64, to_s: f64, max_points: u32) -> Result<Vec<ChartSeriesData>>` — runs LTTB per visible viewport and returns compact `Float64List` arrays (`t`, `v`, gap ranges, clipped ranges) to Dart.
  - `query_pose_at(&self, t_s: f64) -> PoseSnapshot` and `query_trail(&self, max_points: u32) -> TrailData` — drives 3D replay without transferring 104 Hz quaternions to Dart.
  - `export_session(raw_bytes, meta_json, format: Csv | Zip) -> Result<Vec<u8>>` and `import_session(bytes, filename) -> Result<ImportedSession>` (async).

**Done when:** fusion on a synthetic rotation dataset (generated from a known quaternion trajectory) stays within ≤1° of ground truth for pitch and roll and ≤2° for yaw after 60 s; CSV round-trip is bit-exact for raw columns. With magnetometers, on the synthetic set above (hard/soft iron, noise, ≈0.1 °/s random-walk bias, 20 s disturbance): yaw error ≤2° after 10 min, disturbance excursion ≤5° with recovery within 10 s, calibration fit recovers hard-iron offsets within 1 µT. Combined-field tests: pure rotation gives `m_c = Rᵀ·B`; a linear field gradient cancels in `m_c`; one end missing or clipped falls back with lower trust; gap and clip propagation; resampling with offset sample instants.

### Phase 3 — Flutter shell, bridge, BLE connection (1–2 weeks)

- `flutter_rust_bridge`. **Synchronous FFI** calls for per-packet work (parse and fuse one ~100 ms packet), async calls for session-level work (open, export, import). On web, frb's WASM mode needs cross-origin isolation headers (COOP/COEP) on the host.
- Theme from the [§4](#-4-visual-design-system-monochrome-simple-stick-recognisable) tokens (`ColorScheme.light` / `.dark`) and the overlay tints from [§15.7.5](#1575-charts-charts).
- **App shell per [§15](#-15-app-ui-specification):** `AdaptiveScaffold` with the five destinations, `go_router` with every route from §15.3 (screens may be placeholders), path URLs on web with an SPA fallback, the persistence layer from §15.4 (preferences document, `drift` database, last-route restore), and the shared components needed so far. Done when a restart reopens the last route with its filters on Android, iOS and web.
- **BLE client** (`universal_ble` first, `flutter_reactive_ble` as the fallback; choose after testing reconnection on both platforms, see [§14.3](#143-app-flutter-app)). Permissions, given the minimum versions in [§1.3](#13-target-platforms):
  - **Android (`minSdk` 33):** `BLUETOOTH_SCAN` (with `neverForLocation`) and `BLUETOOTH_CONNECT`; `POST_NOTIFICATIONS` (runtime, needed for the foreground-service notification and the call-back); `FOREGROUND_SERVICE` plus `FOREGROUND_SERVICE_CONNECTED_DEVICE` (and `FOREGROUND_SERVICE_MEDIA_PLAYBACK` if that type is used), required when targeting API 34+. The legacy `BLUETOOTH`/`ACCESS_FINE_LOCATION` permissions are not needed.
  - **iOS 26:** `NSBluetoothAlwaysUsageDescription`, notification authorisation, and the time-sensitive notifications entitlement for the call-back.
- **Connection state machine:** `disconnected → scanning → connecting → handshake (DeviceInfo, version check, topology, magnetometer part) → connected → degraded (link stalled; in paired also: follower missing or sync lost) → reconnecting`. Every state has a UI representation. A stick without a working magnetometer connects normally and runs gyro-only. In `single`, the follower and sync states never occur and their UI is hidden. The app remembers the gateway's MAC for reconnecting and shows the **friendly names "Red end" / "Blue end" from constants** for the two ends (decision Q8).
- **Background operation:** an Android foreground service (type `connectedDevice`, with `mediaPlayback` if needed for cues) and the iOS `bluetooth-central` + `audio` background modes, so sessions, drills and warnings keep running with the screen off.
- **Battery UI:** a battery indicator in the app bar, a warning below a threshold (e.g. 15%), and a stronger warning before a session starts if the charge is unlikely to last. All hidden when the battery pin is left out.

**Done when:** connect, reconnect and background operation work for 30 minutes with the screen off on one Android 13+ and one iOS 26 phone (whatever models are available at testing).

### Phase 4 — Calibration, session flows, live view, audio (3 weeks)

- **Setup view (floor-zero):** "Stand facing shomen. Lay the stick flat on the floor in front of you, **button face up**, red tip towards shomen, blue tip towards you, USB-C to your right. Hold still." Runs the [§2.2](#22-body-frame-and-calibration) checks, including the magnetic-field check and the on-screen confirmation of the red-to-shomen direction, and stores the rotation, the first gyro offsets and the reference field magnitude and dip.
- **Magnetic calibration wizard (`/stick/mag-cal`):** "Wave the stick through every orientation for about 30 seconds, away from steel and electronics." Shows live direction coverage for both ends, fits with `fit_mag_calibration`, runs the axis check, and stores per-end hard-iron and soft-iron terms per stick when the quality checks pass. Offered when no calibration is stored, after a failed check, and as a "Refine from recent sessions" suggestion.
- **Start without magnetic calibration (D41):** after floor-zero passes, allow all session modes without a passing magnetic calibration. Exclude uncalibrated magnetometers from heading hold; with neither end calibrated, use gyro-only heading and show a non-blocking warning with a link to the wizard. Session-zero still applies; in gyro-only mode it sets the heading without a magnetic reference.
- **Reset view:** the session-zero flow. Reached from the session start and from the drift banner. Waits until the stick is still, then stores yaw = 0, the gyro bias and the local magnetic field when available. With "Auto session-zero" (on by default, C13), it completes after ~2 s of stillness when the field check against floor-zero passes. If disabled or the field check fails or is unavailable, wait for a `click` while still.
- **Re-zero during a kata attempt (D42):** while the reset view is open, keep recording raw data but pause the kata reference clock, live scoring and practice cues. On leaving the view (including cancel), resume from the same reference position when a fresh pose is available. Log the pause interval separately from the re-zero marker so replay and warp comparison use the same timeline; do not score samples in the pause. A cancel does not change the heading or write a re-zero marker.
- **Session start:** waits for a `click`, marks session-zero (or runs the automatic variant above), starts recording.
- **Button routing:** `click` is used only in setup, reset and session dialogs and to stop a recording, and is ignored elsewhere. **Long press is handled globally**; see below.
- **Long press = "come back to the app" (call-back).** When someone else is using the phone, a long press on the stick should pull the phone back to Shirotaru. Platform limits:
  - **Android:** posts a high-priority notification on a channel with **vibration disabled** (D34) and plays a call-back audio clip. Bringing the app to the front automatically (a full-screen intent) is restricted on Android 14+ to calling and alarm apps, so tapping the notification is the reliable path.
  - **iOS:** apps cannot bring themselves to the front. The app posts a time-sensitive notification without its own sound (needs the entitlement from Phase 3) and plays the audio clip. Haptics for system notifications are controlled by iOS and cannot be turned off per app; the app itself requests none (D34).
  - It works only while the app is alive in the background with BLE connected. That is guaranteed during a session (foreground service / background modes), not after the OS has terminated the app.
- **Live view (battery-conscious):** fusion runs at 104 Hz in Rust; the UI samples the latest pose at **20 Hz** with exponential smoothing and draws only the stick and a short trailing polyline. Chart layout is skipped. Rendering pauses when the app is backgrounded or the screen is off; **recording, drill cues and warnings continue**.
- **Audio (decision Q5):**
  - **Cue beeps:** a low-latency synthesised tone, generated rather than played from a file. Use a soft envelope (≈10 ms attack/release), a mid frequency (≈600–900 Hz) and a user-adjustable volume, so it is less annoying. A library with waveform generation such as `flutter_soloud` is the candidate; **measure the jitter on the target phones in this phase**.
  - **Pre-recorded clips** for when the phone is not close: phone-link stall, missing blue-end data, call-back (long press), low battery and stick going to sleep. In English, Finnish and Japanese. Every clip, its spoken words, filename and format are listed in **one place**, the [audio clip catalogue (§8)](#-8-audio-clip-catalogue). Placeholders ship until the real recordings exist.

**Done when:** floor-zero rejects a tilted or moving stick, the session flow works using only the stick button, cue jitter is < 20 ms on both test phones, and long press triggers the call-back with the screen off. Verify the separate stall warnings after 10 s and that a stalled phone link suppresses the blue-end clip. Listen to all three language versions and check the 3 s clip limit.

### Phase 5 — Post-session analysis (3–4 weeks)

The analysis screen opens a stored or imported session, runs fusion in Rust **once**, and presents coordinated views with a shared time cursor:

- **Acceleration and angular rate vs. time:** pick X/Y/Z/magnitude for each end and overlay any subset (`fl_chart` `LineChartBarData`). Pinch-zoom and pan use `FlTransformationConfig`.
- **Range selection:** a custom draggable overlay with handles drives the visible viewport (`fl_chart` has no built-in range selector). Gaps appear as hatched regions.
- **3D replay:** a scrubbable timeline, the full downsampled tip trail ([§2.3](#23-what-the-trail-means)), and red/blue ends.
- **Derived metrics:** tip angular velocity, acceleration magnitude, per-plane error and accuracy against the target, magnetic field magnitude and trust, and yaw uncertainty `σ_yaw`.
- The series are prepared once per zoom level (LTTB per viewport) and held in a `ValueNotifier`, so gestures repaint only the chart.
- **Export (Q10, D46):** ZIP with CSV and metadata by default; plain CSV remains available through the platform share sheet.
- **Web:** this screen, the session list, the chart workspace and CSV import are the whole web app.
- Screens, chart rules (any series, overlay of ≤ 4 sessions, X-Y scatter, presets), lineage and the next-session timing editor are specified in [§15.7](#157-screens).

### Phase 6 — Gamification: thrust drills and kata mode (3–4 weeks)

- **Thrust drills:** `ThrustTarget { elevationDeg, azimuthDeg, rollDeg?, marginPct }`. The cue scheduler evaluates the [§2.4](#24-thrust-angle-per-plane-error-and-accuracy) per-plane errors at 20 Hz and uses the **worst used plane**, `e`:
  - `e` ≥ 45° (the reference) → a beep every **2 s**.
  - `margin_deg(marginPct)` < `e` < 45° → the interval **shrinks linearly** to a minimum (e.g. 250 ms) as `e` approaches the margin.
  - **On target** (every used plane within the margin) → **silence**.
  - Default `marginPct` 50 % (22.5°). The user lowers it in settings as they improve; the drill screen shows it as accuracy (100 − margin %).
  - **Starter presets** (editable): thrust at shomen level (0°, 0°), rising (+30°, 0°), descending (−30°, 0°), all with roll ignored.
- **Follow a path (recorded movement comparison, including kata):** any recorded session can serve as a local reference (Q3). A reference can have multiple named presets. Each starts with five scoring options selected: azimuth, elevation, roll, rotation speed and rhythm. The preset controls scoring only; it never changes what is recorded. Each attempt is its own session and can become a reference (D21).
- **Orientation and live cues:** the piecewise-linear time warp supplies the reference pose at each moment. The cue scheduler uses only the selected orientation planes and the applicable margin (`margin_deg`); if no plane is selected, there are no practice beeps. Warning clips are unaffected.
- **Post-session scoring:** rotation speed compares angular-rate magnitude to the reference at the selected playback pace; it is not translational speed. Rhythm compares movement timing to reference beats. The editor suggests beats from the reference recording and lets the author add, move or remove them; reference beats follow the time warp. Show speed and rhythm results separately when selected rather than folding them into the orientation score. Design and test the warp and scoring logic in `shirotaru-fusion` before building the UI.
- **Reference end (D44):** stop comparison scoring and practice cues at the end of the warped reference, show that the comparison is complete, and keep recording raw data until Stop or another existing recording-end condition. The recorded tail remains available in replay and charts but is outside the scoring window.
- **Score coverage (D45):** exclude gaps and other unavailable data from scores. Show coverage alongside each enabled score: scored time over eligible comparison time for orientation and speed, and evaluable beats over eligible beats for rhythm. Intentional re-zero pauses are outside comparison time; unreliable heading remains scoreable with a warning (D39). If no data is scoreable, show "Not enough data" rather than a zero score.

## 🗄️ 6. Session Lifecycle Summary

`connect → (floor-zero if not stored) → (offer magnetic calibration if needed; may skip) → session-zero (click, or automatic) → recording [live view | drill | kata] → stop (click or UI) → stored → analysis → export`. The drift banner opens the reset view; raw recording continues in the same session, with a re-zero marker when the reset succeeds.

- **Recovery:** phone-link loss and paired follower loss follow §3.2. After app termination, recovery never resumes automatically; the manual resume offer follows §15.4.

## 💾 7. Data Layer and Export

- **Storage (decisions Q3, Q4):** on the device only, with one implicit user (no profiles yet). Each session is one append-only binary file of raw `shirotaru-proto` frames (cheap, lossless, can be re-fused when the algorithm improves) plus a metadata row in SQLite through `drift` (UUID, date, duration, mode, calibration quaternion, gaps, firmware version, the calibration snapshot used (floor-zero rotation, gyro offsets, per-end magnetic calibration), and the UI fields in [§15.11](#1511-data-additions-required-by-the-ui)). Size: ≈3.1 KB/s (IMU + magnetometer) → ≈11 MB per hour.
- **Following a path:** any session can be followed directly or through a named preset. Store presets under the reference session, with UUIDs, names, selected scoring options, editable beats and timing. A follow-up stores `follows_id` and snapshots the effective scoring options, beats and warp at start. Editing or deleting a preset does not change old attempts. Include the snapshot in export metadata.
- **Kata re-zero pauses:** store pause start/end markers on the raw session timebase, separate from the frozen reference warp. Replay and warp-aligned comparison exclude these intervals from elapsed reference time. Include the pause intervals in the export metadata so paired CSV and metadata imports preserve alignment.
- **Session exchange (D46):** default to ZIP with the CSV and its metadata. A CSV imported without metadata is useful for sensor charts and approximate 3D replay, not for reproducing the original session. Show the missing-metadata limitation at import and label its replay as approximate. Plain CSV plus its matching metadata receives the same treatment as the ZIP contents.
- **Follow-up without its reference (D47):** import it normally and preserve its original reference UUID, frozen timing and scoring settings, and saved results (including coverage). Its own replay and charts work; the reference ghost, reference-dependent alignment and score recalculation are unavailable until the reference is present. Show which reference is missing and offer Import. Resolve the link automatically by UUID when the matching reference arrives, regardless of import order. Never guess a match by name or timestamps; a metadata-free reference import has a new UUID and cannot restore the link by itself.
- **Web (D19):** imported sessions, presets, settings and view state persist in the browser: `drift` on SQLite WASM (OPFS, falling back to IndexedDB), raw frames in OPFS. Nothing leaves the browser.
- **CSV export schema v2** (RFC 4180, `.` decimal separator, UTF-8, no comment lines; the version is identified by the exact header row):

  ```
  t_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,az_mps2,gx_radps,gy_radps,gz_radps,mx_raw,my_raw,mz_raw,mx_ut,my_ut,mz_ut,event
  ```

  - Times are µs since session-zero in the gateway's timebase. `end` is `red`/`blue`, the same in both topologies. SI columns are in the **calibrated body frame**, so the file replays without the device. Raw columns preserve exact values for round-trip import. The magnetometer columns are in raw counts and in µT after calibration (body frame). IMU rows (104 Hz) leave the magnetometer columns empty, and magnetometer rows (50 Hz) leave the IMU columns empty.
  - Event rows leave all sensor columns empty and set `event` to one of `session_zero`, `re_zero`, `press_start`, `press_end`, `gap_start`, `gap_end`.
  - A second file, `…_meta.json`, holds the session UUID, name, notes, original reference UUID (the exported `follows_id` even if unresolved locally), timing and scoring snapshots, saved scores and coverage when available, calibration (floor-zero rotation, gyro offsets, per-end magnetic calibration, `yaw_offset` and the stored shomen field reference), full-scale ranges, magnetometer ODR and range, firmware version and app version. It is included in the ZIP, and the plain-CSV export offers it as well. **Schema v1** files (no magnetometer columns, identified by their header row) still import as gyro-only sessions. Importing the metadata keeps the session's UUID, so it has the same URL on every device.

- **Filename (decision Q10):** `shirotaru_<session start, ISO 8601 basic format, local time with offset>.csv`, e.g. `shirotaru_20261201T154714+0200.csv`. The basic format avoids `:`, which is invalid in Windows and some Android file names. The zip option produces `shirotaru_20261201T154714+0200.zip` containing the CSV and the metadata file.

### 7.1 Binary session file format (`.sbo`)

Each session's raw data is stored as a self-contained, append-only `.sbo` file (`<session_uuid>.sbo`) so sessions can always be re-fused or used directly as integration-test fixtures without SQLite:

```
Header:  [magic: b"SBO1" (4 B)][header_len: u32 LE][header_json: UTF-8][crc16: u16 LE]
Records: [len: u16 LE][kind: u8][payload: len B][crc16: u16 LE] ... (repeated until EOF)
```

- `header_json` stores `session_id`, `started_at`, `DeviceInfo` snapshot, `floor_zero_quat`, per-end `mag_cal` and `gyro_offsets`, full-scale ranges, and `app_version`.
- `kind = 0x01` (`WireFrame`): exact `shirotaru-proto` payload received from the gateway.
- `kind = 0x02` (`AppMarker`): `postcard`-encoded app-side event (`session_zero`, `re_zero`, `gap_start`, `gap_end`, `heading_degraded_start`, `heading_degraded_end`, `reference_pause_start`, `reference_pause_end`) with `t_us: u64`. `session_zero` and `re_zero` also carry the yaw offset and the captured local field if available, so re-fusion uses the same reference.
- **Crash recovery (C11):** during recording, writes are flushed roughly every 1 s. If the app is killed mid-write, scan and truncate the file at the last valid CRC boundary. Retain the recording's gateway identity, `boot_id`, last progress time, and recovery position so the app can check the manual-resume conditions in §15.4. Resume from the last valid record, replaying any available buffered data and marking unrecoverable samples as gaps; otherwise finalise the session as interrupted.

### 7.2 SQLite schema (`drift`), soft-delete and `FileStore`

| Table                        | Key columns & constraints                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `sessions`                   | `id TEXT PK`, `owner_id TEXT NULL`, `name TEXT`, `notes TEXT`, `started_at INT`, `duration_ms INT`, `mode TEXT`, `follows_id TEXT NULL REFERENCES sessions(id) ON DELETE SET NULL`, `timing_snapshot_json TEXT NULL`, `scoring_snapshot_json TEXT NULL`, `calibration_json TEXT`, `firmware_version TEXT`, `topology TEXT`, `gap_count INT`, `interrupted INT`, `imported_at INT NULL`, `accuracy_summary REAL NULL`, `deleted_at INT NULL`. Indexes: `(deleted_at, started_at DESC)`, `follows_id`, `mode`. |
| `sessions` (exchange fields) | `reference_uuid TEXT NULL` (original reference UUID, not a foreign key), `saved_scores_json TEXT NULL` (scores and coverage), `approximate_replay INT` (metadata missing). Index `reference_uuid` for relinking.                                                                                                                                                                                                                                                                                             |
| `timing_drafts`              | `session_id TEXT PK REFERENCES sessions(id) ON DELETE CASCADE`, `json TEXT`, `updated_at INT`                                                                                                                                                                                                                                                                                                                                                                                                                |
| `movement_presets`           | `id TEXT PK`, `reference_session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE`, `name TEXT`, `json TEXT`, `schema_v INT`, `updated_at INT`                                                                                                                                                                                                                                                                                                                                                              |
| `chart_presets`              | `id TEXT PK`, `name TEXT`, `json TEXT`, `schema_v INT`, `updated_at INT`                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `drill_presets`              | `id TEXT PK`, `name TEXT`, `elevation_deg REAL`, `azimuth_deg REAL`, `roll_deg REAL NULL`, `margin_pct INT`, `is_starter INT`                                                                                                                                                                                                                                                                                                                                                                                |
| `view_states`                | `entity_id TEXT PK`, `json TEXT`, `schema_v INT`, `updated_at INT`                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `stick_calibrations`         | `stick_id TEXT PK`, `gyro_offset_json TEXT`, `mag_cal_json TEXT`, `quality REAL`, `updated_at INT`. Per stick (ID / bond); the session keeps the snapshot it used in `calibration_json`, so old sessions stay re-fusable with a newer calibration on request.                                                                                                                                                                                                                                                |

- **Lineage deletion safety:** `follows_id` is the resolved local link and uses `ON DELETE SET NULL`; retain `reference_uuid`, both snapshots and saved results. Deleting a reference deletes its named presets, not child recordings. Unresolved links show "Reference not on this device" and can be restored by re-importing the original UUID.
- **10 s undo soft-delete:** deleting a session sets `deleted_at = now`, immediately hides it from queries, and purges the DB row and `.sbo` file after the 10 s `UndoSnackBar` expires. On app start, any rows with `deleted_at` older than 10 s are garbage-collected.
- **Mobile & Web `FileStore` interface:** raw `.sbo` files are accessed through an abstract `FileStore` interface:
  - **Mobile (`MobileFileStore`):** `path_provider` + `dart:io` append-only file in app-private storage.
  - **Web (`WebFileStore`):** browser OPFS via `package:web` (`navigator.storage.getDirectory()`), falling back automatically to chunked BLOB rows in `drift` (`session_blobs(session_id, chunk_index, bytes)`) when OPFS is unavailable (e.g. private browsing).

## 🔊 8. Audio Clip Catalogue

This section is the **single source of truth** for pre-recorded clips. Clips exist only for warnings that interrupt practice; non-blocking banners are visual only ([§15.8](#158-accessibility)). When the repository is created it moves to `app/assets/audio/README.md` and this section links there. Cue beeps are synthesised at runtime ([Phase 4](#phase-4--calibration-session-flows-live-view-audio-3-weeks)) and are not clips.

**Languages (C5):** English (`en`), Finnish (`fi`) and Japanese (`ja`) for both UI and clips from the first release. The clip language follows the app language setting, which defaults to the device locale and falls back to English. The UI uses Flutter `gen-l10n`.

**Files:** `app/assets/audio/<lang>/<id>.mp3`, e.g. `app/assets/audio/fi/battery_low.mp3`.

| ID                 | Trigger                                                                      | English                                              | Finnish                                           | Japanese                                                   |
| ------------------ | ---------------------------------------------------------------------------- | ---------------------------------------------------- | ------------------------------------------------- | ---------------------------------------------------------- |
| `link_stalled`     | 10 s without phone-link data progress (§3.2)                                 | "Phone link interrupted."                            | "Yhteys puhelimeen katkesi."                      | 「スマホとの通信が途切れました。」                         |
| `follower_stalled` | `paired`: 10 s without blue-end data while the phone link is healthy (§3.2)  | "Blue-end data missing."                             | "Sinisen pään tiedot puuttuvat."                  | 「青側のデータが届いていません。」                         |
| `callback`         | Long press on the stick button (Phase 4)                                     | "The stick is calling. Please return to the app."    | "Sauva kutsuu. Palaa sovellukseen."               | 「スティックが呼んでいます。アプリに戻ってください。」     |
| `battery_low`      | Stick battery below the warning threshold (e.g. 15 %, Phase 3)               | "Stick battery low."                                 | "Sauvan akku on vähissä."                         | 「スティックの電池残量が少なくなっています。」             |
| `stick_sleeping`   | `PowerNotice(no_motion)`: the applicable stillness timeout elapsed (Phase 1) | "Stick going to sleep. Press the button to wake it." | "Sauva menee lepotilaan. Herätä se painikkeella." | 「スティックがスリープします。ボタンを押すと起動します。」 |

All clips are **placeholders** until recorded.

**Format (all clips):** MP3, mono, 44.1 kHz, 96 kbit/s CBR; at most 3 s; leading and trailing silence trimmed to ≤50 ms; peaks ≤ −1 dBFS, loudness normalised to about −16 LUFS so all clips play at the same volume. MP3 decodes on Android, iOS and web, and `flutter_soloud` loads it directly.

**Placeholders** are generated from the text above with a text-to-speech voice per language, in the final format and filename, so replacing them later is a file swap with no code change. Adding a clip means adding a row here first, with all three languages.

## 🧪 9. Testing Strategy

The most important rule is still **hardware tests never block PRs**.

### Unit tests (every push)

| Layer                | What to test                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Tool                                                                                                                             |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `shirotaru-proto`    | postcard round-trip, CRC, version handling, **property tests** on malformed frames                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `cargo test`, `proptest`                                                                                                         |
| `shirotaru-fw-logic` | debounce, still detector (separate idle and recording timeouts), ring-buffer wrap, cumulative ACK, gap detection, offset+skew estimator, FIFO timestamp reconstruction, magnetometer poll timestamping (including skipped samples), `MagPacket` shared-`seq` ACK and gap handling                                                                                                                                                                                                                                                                                                                                             | `cargo test` on the host (crate is `no_std` outside `cfg(test)`)                                                                 |
| `shirotaru-fusion`   | fusion against a **synthetic ground-truth trajectory**, LTTB/RDP, per-plane error (including near-vertical targets), `margin_deg` / accuracy, cue-interval mapping, time warp, drift detector, CSV round-trip, **combined tips** (pure rotation about the centre → centre force = gravity only; pure translation → equals each tip; gap and clip propagation; resampling with offset sample instants), **magnetic calibration** fit on synthetic hard/soft iron, **combined field** (pure rotation → `Rᵀ·B`; linear gradient cancels; one end missing), trust gate and heading hold with a disturbance window, bias estimator | `cargo test`                                                                                                                     |
| Dart                 | widgets, theme tokens, chart-data transforms, cue scheduler, connection state machine, click/long-press derivation, golden images of key screens (including the 3D `CustomPainter` and the coverage sphere), a **no-haptics test** (mocks the `flutter/platform` channel and fails if any screen triggers a `HapticFeedback` call)                                                                                                                                                                                                                                                                                            | `flutter test`, with the Rust bridge **mocked** behind a Dart interface so plain `flutter test` does not need the native library |

The firmware's hardware access sits behind small traits (`ImuRead`, `Clock`, `RadioSend`, `BleLink`). The real implementations bind to `esp-hal`; tests use synthetic sequences.

### Integration tests

| Boundary           | How                                                                                                                                                                                                                             | When                                                                      |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Rust ↔ Dart bridge | `cargo build` the bridge crate, then `flutter test integration_test -d linux` (Linux desktop enabled **only as a test host**) under `xvfb-run`, with `RustLib.init()` in `setUpAll`                                             | PR, path-filtered to `crates/**`, `app/rust/**` and the bridge Dart files |
| Session flow       | replay a pre-recorded binary session through the real bridge: open → fuse → analysis → scrub → export → re-import                                                                                                               | same job                                                                  |
| Firmware on QEMU   | Espressif QEMU fork with ESP32-C3 support: framing, ring-buffer behaviour, and topology-specific task wiring for each of the three variants (radio is not emulated, so sync is tested with an injected `RadioSend`/`RadioRecv`) | nightly                                                                   |

### On hardware (manual or nightly self-hosted)

`embedded-test` + `probe-rs` over the C3's **built-in USB-Serial-JTAG** (no external probe needed). It tests real IMU FIFO timing, magnetometer polling and chip detect, the switch-isolated sensor bus (`single`), ESP-NOW beacons and BLE coexistence (`paired`), and button debounce.

### Golden discipline

Goldens are **verified** in the normal `flutter test` run. They are **regenerated only** by a manual `workflow_dispatch` workflow on the same Linux image; its output artifact is reviewed and committed. PR jobs never run `--update-goldens`, because that overwrites the reference images and could never fail.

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
      - run: flutter gen-l10n && test ! -s build/untranslated.json # all en/fi/ja keys present
      - run: dart format --output=none --set-exit-if-changed lib test
      - run: flutter analyze
      - run: '! grep -rEn "HapticFeedback|Feedback\.for|package:vibration" lib' # D34: no haptics anywhere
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
- Android debug APK build (the merged manifest must not contain the `VIBRATE` permission, D34) and `flutter build web --wasm`, with the WASM build of `shirotaru-fusion`.
- **iOS build** (`flutter build ios --no-codesign`) on a macOS runner **weekly**, not nightly, because macOS minutes cost 10× Linux minutes.
- Optional self-hosted job for `embedded-test` on real hardware.

### Manual workflows

- `update-goldens` (`workflow_dispatch`) regenerates and uploads golden images.

## 📋 11. Decisions Log

| #         | Topic                                 | Decision                                                                                                                                                                                                                                                                                                                                              | Applied in                   |
| --------- | ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| Q1        | ACK protocol                          | **10 s** without progress → matching warning clip and banner; distinguish the phone link from missing follower data (C6). Cumulative ACK, ≥15 s ring buffer, `Gap` reporting.                                                                                                                                                                         | §3.1, §3.2, Phase 1, Phase 4 |
| Q2        | Yaw drift                             | **Session-zero, plus magnetometer heading hold and gyro-bias estimation, is enough.** The magnetometers bound the yaw drift ([§2.5](#25-magnetometers-and-heading-hold)); the app shows a non-blocking banner that opens the reset view only when the heading can no longer be held. The zero-angular-rate (bias) update is part of the design (D33). | §2.5, Phase 2, Phase 4       |
| Q3        | Kata reference storage                | **On the device only.**                                                                                                                                                                                                                                                                                                                               | §7, Phase 6                  |
| Q4        | Users                                 | **Single user**, no login or profiles for now; URLs and IDs prepared for later profiles/cloud (D18).                                                                                                                                                                                                                                                  | §0, §7, §15.3                |
| Q5        | Audio                                 | **Low-latency synthesised soft beep** for cues; **pre-recorded clips** for phone-link stall, missing blue data, call-back, low battery and stick sleeping.                                                                                                                                                                                            | Phase 4, §8                  |
| Q6        | Phone link                            | **Phone ↔ gateway over BLE.** In `paired` the follower reaches the master over ESP-NOW.                                                                                                                                                                                                                                                               | §1.2, §3                     |
| Q7        | Battery                               | One shared protected 1S cell, typically 3.7 V nominal / 4.2 V full. At least 2 hours of continuous full use per topology, excluding deep sleep. Gateway telemetry on connect and every 30 s when voltage sensing is fitted.                                                                                                                           | §1.1, §3, Phase 1, Phase 3   |
| Q8        | End identity                          | **Friendly names "Red end" / "Blue end" from constants** in `shirotaru-proto`. Data is tagged by end, not board; firmware roles come from the build-time topology, not a MAC table.                                                                                                                                                                   | §1.2, Phase 3                |
| Q9        | Haptics                               | **None, anywhere:** no motor on the stick, no phone vibration or haptic API calls (D34).                                                                                                                                                                                                                                                              | §0 non-goals, §15.9          |
| Q10       | Export                                | **ZIP with CSV and metadata** by default (D46); CSV remains available and importable, including on web. Filename stem `shirotaru_<ISO 8601 date-time>`.                                                                                                                                                                                               | §7, Phase 5                  |
| D1        | Frame                                 | X forward / Y left / Z up (right-handed). Floor-zero: standing facing shomen, stick in front, **red towards shomen, blue towards the user**, button up, USB-C to the user's right → +X = blue→red, USB-C faces −Y.                                                                                                                                    | §2                           |
| D2        | Hardware                              | ESP32-C3 + GY-LSM6DS3 (DS3 or DS3TR-C) at 104 Hz + QMC5883L magnetometer (HMC5883L accepted) at 50 Hz at each tip (D29).                                                                                                                                                                                                                              | §1, §3                       |
| D3        | Platforms                             | Android, iOS; Web as CSV viewer with known connectivity limits.                                                                                                                                                                                                                                                                                       | §1.3                         |
| D4        | Long press                            | Global "call the phone back" (notification plus audio clip; platform limits apply).                                                                                                                                                                                                                                                                   | Phase 4                      |
| D5        | 3D                                    | `CustomPainter` + `vector_math`.                                                                                                                                                                                                                                                                                                                      | §4                           |
| D6        | Topology                              | **Build-time Cargo feature:** `topology-single` (one ESP 75 cm from the blue tip, two sensor pairs at the tips), `topology-paired-master` or `topology-paired-follower` (exactly one). Paired builds also take `SHIROTARU_STICK_ID`. Master = red end = gateway. `single` is built first and is the fallback if coexistence fails.                    | §1.2, Phase 1, §10           |
| D7        | Electrical protection                 | Cell with built-in protection, protected charger, switch, PTC fuse, reverse-polarity MOSFET, OR-ing diode to each board's 5V pin, bulk and decoupling capacitors, pull-ups, series resistors, ESD arrays, keyed connectors. IMUs on 3V3 only.                                                                                                         | §1.1.1, Phase 1              |
| D8        | Physical layout                       | `single` ESP **75 cm from the blue tip**. Button in a **small recessed hole 80 cm from the blue tip** in both topologies, on a gateway GPIO through a series resistor (`paired`: master, ~1 m line). Protected 1S cell near the centre with thick power wires. ESP USB-C faces right (−Y). Other mechanical details are settled with the prototype.   | §1.1, §1.1.1, §1.2           |
| D9        | Board and pins                        | ESP32-C3 SuperMicro in `single` and on both ends in `paired`. Verify pin mapping in the prototype against [§1.1.2](#112-pin-requirements): full `single` = 5 GPIOs; master 4; follower 3. Drop order: battery voltage → follower INT1 wake → switch `RESET`.                                                                                          | §1.1, §1.1.2, §3, Phase 1    |
| D10       | Stick size                            | **182 cm long, 30 mm diameter.** IMU lever arms ±88 cm; 3D mesh to scale.                                                                                                                                                                                                                                                                             | §0, §2.2, §2.3, §4           |
| D11       | Accuracy margin                       | Error measured **per plane** (XY, XZ, YZ). Margin = percentage of **45° per plane**, **default 50 %** (22.5°), lowered as the user improves. UI shows **accuracy = 100 − margin %**. One shared `margin_deg` function.                                                                                                                                | §2.4, Phase 2, Phase 6       |
| D12       | Audio clips                           | Placeholders until recorded; text, filenames and format in one place; **English, Finnish, Japanese**.                                                                                                                                                                                                                                                 | §8, Phase 4                  |
| D13       | Platforms and devices                 | **Android 13 (API 33)+, iOS 26+**; any phone with BLE access from Flutter; no fixed test devices. Web stays a CSV viewer.                                                                                                                                                                                                                             | §1.3, Phase 3                |
| D14       | Distribution                          | Apple Developer account, TestFlight and web hosting with COOP/COEP are available; not documented in this plan.                                                                                                                                                                                                                                        | —                            |
| D15       | Sensor orientation                    | Mirrored: IMU and magnetometer component side up, printed +X towards their own tip. Red `R_sb` = `R_sm` = identity, blue `R_sb` = `R_sm` = 180° about Z. The magnetometer chip's own axes are checked from data (H1). Adjusted when the hardware exists.                                                                                              | §2.2, §2.5                   |
| D16 / C3  | Deep sleep                            | **Separate idle and recording stillness timeouts**, both defaulting to 1 minute and adjustable independently in the app. The gateway saves and reports the applied values. `PowerNotice` ends and saves an active recording; wake is by button.                                                                                                       | §3, Phase 1, §8, §15.7.6     |
| D17       | Name                                  | **Shirotaru** everywhere: `shirotaru-*` crates, BLE name `shirotaru-<id>`, `SHIROTARU_STICK_ID`, export files `shirotaru_<date-time>`.                                                                                                                                                                                                                | all                          |
| D18       | URLs                                  | **Owner-agnostic resource URLs** with UUID v4 IDs: `/sessions/<uuid>`. Future profiles only scope list routes (`/u/<profileId>/…`, reserved). Every screen has a URL; view state in query parameters.                                                                                                                                                 | §15.3                        |
| D19       | Web persistence                       | **Web persists** imported sessions, presets, settings and view state in browser storage (`drift` on SQLite WASM/OPFS).                                                                                                                                                                                                                                | §1.3, §7, §15.4              |
| D20       | Charts                                | Any series vs time, **X-Y scatter** (also across aligned sessions), **overlay ≤ 4 sessions** (session-zero or warp alignment), **saved presets**. One chart per view (no stacked charts), no cross-session trend charts, no formula series. Max 2 Y-axes. Overlay colour = session (four overlay tints), end = marker.                                | §15.7.5                      |
| D21       | Lineage                               | Every recording is its own session; **any session can be the path for the next** (chain/tree).                                                                                                                                                                                                                                                        | §7, §15.7.3, Phase 6         |
| D22       | Wake lock                             | Screen kept awake while Live is visible (setting, default on).                                                                                                                                                                                                                                                                                        | §15.7.1                      |
| D23       | UI quality bar                        | Everything remembered across restarts; a recording never resumes automatically. WCAG 2.2 AA + 48 dp targets (72 dp for practice controls). Material 3 window size classes, 320 dp minimum, 200 % text.                                                                                                                                                | §15.4, §15.5, §15.8          |
| D24       | Combined tips                         | Chart setting **separate / combined / both** merges the two tips into stick-level movement (centre force, room-frame movement without gravity, angular rate and acceleration, tip speed, disagreement) and the combined magnetic field with its disagreement and trust, computed in `shirotaru-fusion`.                                               | Phase 2, §9, §15.7.5         |
| D25       | BLE security                          | **Bonded (LE Secure Connections Just Works)** on all GATT characteristics, persisted in ESP32-C3 flash (`esp-storage` + `trouble-host` `security`). Hold button ≥ 5 s at boot/wake to clear bonds and pair a new phone.                                                                                                                               | §3.5, Phase 1, §14.1         |
| D26       | Flutter architecture                  | **Riverpod** (`flutter_riverpod`) for state management and DI; `ValueNotifier` inside controllers for 20 Hz pose and chart viewport repaints. `ConnectionController` and `RecordingController` are app-scoped (`keepAlive`); Android foreground service keeps the main Flutter isolate alive.                                                         | §14.3, §15.12                |
| D27       | Protocol & FFI hygiene                | `u64` µs timestamps, `boot_id` ACK epoch reset on wake, `Diagnostics` and `FollowerInfo` messages, CRC-16/IBM-3740 framing. Opaque Rust handles (`LiveSessionHandle`, `AnalyzedSessionHandle`) keep dense 104 Hz arrays in Rust.                                                                                                                      | §3, Phase 2                  |
| D28       | Storage & lineage                     | Self-contained length-prefixed `.sbo` binary files with CRC crash recovery; `drift` `follows_id` uses `ON DELETE SET NULL`; 10 s soft-delete undo; unified `FileStore` (`dart:io` on mobile, OPFS via `package:web` with `drift` BLOB fallback on web).                                                                                               | §7.1, §7.2, §14.3            |
| D29       | Magnetometer                          | One **QMC5883L** beside each IMU, same orientation. Firmware detects the chip and also accepts the HMC5883L (many GY-271/GY-273 listings ship either): probe 0x0D (ID register 13 = `0xFF`) and 0x1E (ID registers `H`,`4`,`3`); anything else is reported `unsupported`. The magnetometer is optional: absent or failed means gyro-only.             | §1.1, §2.5, Phase 1          |
| D30       | I²C switch                            | `single`: ESP → **2-channel I²C switch** (TCA9543A/PCA9543A) → two branches, each with IMU `0x6A` + magnetometer `0x0D`. Both chips have fixed addresses and the magnetometers are I²C-only, so there is **no SPI**. Target 400 kHz. `paired`: no switch.                                                                                             | §1.1, §1.1.2, Phase 1        |
| D31       | Magnetometer on the wire              | **Raw per end** in its own `MagPacket`, sharing the per-end `seq` with `ImuPacket`, so `Ack` and `Gap` are unchanged. The two tips are combined only in `shirotaru-fusion`, after calibration, axis mapping and time alignment.                                                                                                                       | §3, Phase 2                  |
| D32       | Magnetometer role                     | Corrects **yaw only**, gated by a trust score and reduced at high angular rate; the accelerometer keeps tilt. Full-vector correction is an experiment, off by default.                                                                                                                                                                                | §2.5, Phase 2                |
| D33 / C13 | Automatic zeroing                     | Layered: gravity level, per-end gyro bias from stillness, heading captured at session-zero and then held, magnetic calibration refined from sessions. Auto session-zero is on by default and adjustable; it falls back to manual confirmation if the magnetic field check fails or is unavailable.                                                    | §2.5, Phase 2, Phase 4       |
| D34       | No haptics                            | **No haptics anywhere**: no vibration motor on the stick, no phone vibration or `HapticFeedback` call. Notification channels have vibration off; iOS system notification haptics are OS-controlled and not requested. Enforced by a no-haptics widget test, a CI grep and a manifest check.                                                           | §0, §15.9, §9, §10           |
| D35       | Spec rule                             | The spec states **only current decisions**: no "earlier draft" asides; history lives in git.                                                                                                                                                                                                                                                          | all                          |
| D36       | CSV schema v2                         | Adds magnetometer columns (`mx/my/mz` raw and µT) as their own rows; the importer reads v1 (gyro-only) and v2.                                                                                                                                                                                                                                        | §7                           |
| D37       | Phone-link recovery                   | Warn at 10 s, recover the same recording within 30 s of last progress if the gateway has not rebooted, and mark unrecoverable samples as gaps. Otherwise save as interrupted.                                                                                                                                                                         | §3.2, Phase 1, §6            |
| D38       | Paired follower loss                  | While the phone link is healthy, keep recording red, recover buffered blue data when available, and mark unrecoverable blue intervals as gaps.                                                                                                                                                                                                        | §3.2                         |
| D39       | Unreliable heading                    | Keep recording, scoring and playing practice cues when a pose is available. Show a non-blocking warning and retain the degraded intervals for review.                                                                                                                                                                                                 | Phase 2, §15.7.1             |
| D40       | Missing IMU stream                    | Keep recording available data, but pause live scoring and cues until both IMU streams provide fresh data.                                                                                                                                                                                                                                             | Phase 2, §3.2                |
| D41       | Magnetic calibration at session start | A passing floor-zero is required, but a passing magnetic calibration is not. Allow all modes; if neither magnetometer is calibrated, start gyro-only with a warning and link to calibration. Session-zero still applies.                                                                                                                              | Phase 4, §6                  |
| D42       | Kata re-zero                          | Pause the reference clock, scoring and cues while the reset view is open. Keep raw recording and log the pause for replay and comparison.                                                                                                                                                                                                             | Phase 4, §7                  |
| D43 / C1  | Recorded movement scoring             | Extend Follow a path to any movement, including kata. Multiple named presets per reference; azimuth, elevation, roll, rotation speed and rhythm selected by default. Suggest editable rhythm beats. Only orientation affects live beeps; speed and rhythm are scored separately after recording. Standalone thrust roll remains optional.             | §2.4, Phase 6, §7, §15.7.3   |
| D44       | End of reference                      | Stop comparison and cues at the reference end; keep recording until Stop or another existing recording-end condition.                                                                                                                                                                                                                                 | Phase 6                      |
| D45       | Score coverage                        | Exclude unscorable data and intentional re-zero pauses; show coverage alongside each selected score.                                                                                                                                                                                                                                                  | Phase 6                      |
| D46       | Session exchange format               | Default to ZIP with CSV and metadata. Plain CSV without metadata supports charts and labelled approximate 3D replay under a new UUID.                                                                                                                                                                                                                 | §7, Phase 5                  |
| D47       | Missing reference on import           | Import the follow-up with its original reference UUID and saved scores and coverage. Relink automatically when that UUID is present; until then only reference-dependent features are unavailable.                                                                                                                                                    | §7, §15.7.3                  |
| C7        | Chart series limit                    | At most 8 visible traces total, counting each plotted overlay trace separately. Keep the 2 Y-axis and 4-session limits.                                                                                                                                                                                                                               | §15.7.5                      |
| C8        | Top-level navigation                  | Live, Sessions, Charts, Stick and Settings on mobile; Sessions, Charts and Settings on web.                                                                                                                                                                                                                                                           | §15.2                        |
| C12       | Combined chart defaults               | New charts default to Combined; Separate and Both remain available. Movement defaults to gravity-free acceleration in the room frame, angular values to the body frame, and the angular-acceleration low-pass to ~15 Hz.                                                                                                                              | Phase 2, §15.7.5             |
| C2        | Starter thrust presets                | Keep the three editable starters: level, rising +30°, and descending −30°, facing shomen with roll off.                                                                                                                                                                                                                                               | Phase 6                      |
| C10       | Timing editor                         | Keep 0.5–2× pace per segment with an optional orientation tolerance override. Changing pace also changes speed targets and beat timing.                                                                                                                                                                                                               | Phase 2, Phase 6, §15.7.3    |
| C5        | Release languages                     | Ship English, Finnish and Japanese for both the UI and spoken clips from the first release.                                                                                                                                                                                                                                                           | §8, §15.10                   |
| C6        | Warning clip wording                  | Use distinct phone-link and blue-end data warnings, with phone-link priority if stalled. Keep the existing call-back, low-battery and sleep copy. The approved text is in §8.                                                                                                                                                                         | §3.2, §8, §15.8              |
| C11       | App termination                       | Recover valid data and offer manual resume only on the same gateway and boot within the 30 s recovery window. Never auto-resume; otherwise save as interrupted.                                                                                                                                                                                       | §7.1, §15.4                  |
| C9        | Stop confirmation                     | Phone Stop asks for confirmation; one stick click stops directly. Both save the session.                                                                                                                                                                                                                                                              | §15.7.1, §15.9               |

## ❓ 12. Remaining Open Questions

The software review is complete. Decisions are recorded in [§11](#-11-decisions-log); the remaining checks are for the prototype, not open software decisions.

### 12.1 Software decisions, in review order

1. **Recording lifecycle and controls:** Decided (C3, C9, C11, D37, D38).
2. **Calibration and degraded tracking:** Decided (C13, D39–D42).
3. **Drills and kata:** Decided (C1, C2, C10, D43–D45).
4. **Session exchange and replay:** Decided (D46, D47).
5. **Charts and navigation:** Decided (C7, C8, C12).
6. **Language and audio copy:** Decided (C5, C6).

### 12.2 Prototype checklist (not for software review)

The board and sensor models are decided. Finalise the remaining hardware details and tune measurement-dependent defaults on the prototype; the current values are starting points.

| #   | Item                                                                                                                                                                                                                                                            | Where         |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| H1  | Actual IMU and magnetometer breakout orientation and the magnetometer chip's own axes; adjust `R_sb` / `R_sm` if they differ from D15.                                                                                                                          | §2.2, §2.5    |
| H2  | GPIO mapping on the actual ESP32-C3 SuperMicro boards against §1.1.2, and which §1.1.1 parts are already on the boards.                                                                                                                                         | §1.1          |
| H3  | Sensor bus speed (400 or 100 kHz) and switch behaviour with a shorted branch, from the long-bus and switch spike.                                                                                                                                               | Phase 1       |
| H4  | Mechanical mounting, component placement, wiring, power and protection details; in `paired`, verify the current button wiring to the master (~1 m line). Measure active and deep-sleep current and qualify the cell for two hours of full use in each topology. | §1.1, Phase 1 |
| H5  | Field quality at the tips: current-induced fields (BLE idle versus streaming, wire positions), steel in the mount.                                                                                                                                              | Phase 1       |
| H6  | Real yaw accuracy with magnetic heading hold in the actual dojo (target ≤3° typical, ≤5° at the 95th percentile) and the trust thresholds.                                                                                                                      | §2.5, Phase 2 |

| H7 | Verify the magnetometer starting values: 50 Hz ODR, ±2 G range, and trust gates (field ±15 %, dip ±8°, disagreement max(2 µT, 5 %)). | §2.5, Phase 2 |

## ⚠️ 13. Risks

| Risk                                                                                                              | Impact                                                                 | Mitigation                                                                                                                                                                                                                      |
| ----------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| BLE + ESP-NOW coexistence on a single-core C3 (`paired`)                                                          | Packet loss, latency                                                   | Spike in Phase 1; fallback: `topology-single`                                                                                                                                                                                   |
| Long sensor cables (~104 cm and ~72 cm from the ESP) in `single`                                                  | Bus errors, corrupted samples                                          | Spike in Phase 1; I²C switch isolating the two branches, 400 kHz (100 kHz fallback), 2.2 kΩ pull-ups with the module pull-ups removed as needed, series damping resistors, twisted pairs; CRC/NACK counters reported to the app |
| Electrical damage (short, reversed connector, USB back-feed, ESD, brown-out)                                      | Destroyed boards or battery hazard                                     | §1.1.1 protection parts; bench-supply bring-up before the battery is connected                                                                                                                                                  |
| Too few free GPIOs on the chosen ESP board                                                                        | Features lost or riskier bus                                           | Choose the board from [§1.1.2](#112-pin-requirements); drop pins in the stated order                                                                                                                                            |
| Stick sleeps during a still moment of practice                                                                    | Session ends unexpectedly                                              | `PowerNotice` and the `stick_sleeping` clip; still detector thresholds tuned on real practice data                                                                                                                              |
| Two sticks in one dojo (`paired`)                                                                                 | Follower syncs to the wrong master                                     | Build-time `SHIROTARU_STICK_ID` in beacons and packets                                                                                                                                                                          |
| LSM6DS3 is NRND; module variants differ; the "GY-271/GY-273" module may carry a QMC5883L or an HMC5883L           | Supply, driver differences                                             | Support DS3 and DS3TR-C via `WHO_AM_I` and both magnetometers via chip detect; keep the drivers behind `ImuRead` / `MagRead`; a missing magnetometer means gyro-only                                                            |
| Mobile OS background limits                                                                                       | Lost data or cues with the screen off; long-press call-back unreliable | Foreground service and background modes; test early on real phones; document the limits                                                                                                                                         |
| Audio jitter on some phones                                                                                       | Drill cues feel imprecise                                              | Synthesised tone; measure in Phase 4; adjustable lookahead                                                                                                                                                                      |
| Yaw drift during long kata                                                                                        | Kata comparison inaccurate                                             | Magnetometer heading hold, per-end gyro-bias estimation, session-zero, drift detector and banner (§2.5)                                                                                                                         |
| Magnetic disturbance (steel in floor or walls, nearby electronics, wires near the tips, steel parts in the mount) | Wrong or jumping heading                                               | Disagreement meter between the two tips, field-magnitude and dip gates, reduced gain at high rate, automatic fall-back to gyro-only, magnetic hygiene rules in §1.1.1, field-quality check (H5)                                 |
| Steep magnetic dip (southern Finland ~73°)                                                                        | Heading is noisy and amplifies tilt error ×3.3                         | Yaw-only correction against the filter's own tilt; expose `σ_yaw`; validate on hardware (H6)                                                                                                                                    |
| Magnetometer sample timing without a FIFO                                                                         | Heading error on fast rotation                                         | 10 ms polling, estimator-based timestamps, `\|ω\|` gate, skipped-sample counter                                                                                                                                                 |
| `fl_chart` performance with dense series                                                                          | Janky zoom                                                             | LTTB per viewport, `ValueNotifier` isolation                                                                                                                                                                                    |
| Browser evicts or the user clears web storage                                                                     | Imported sessions disappear on web                                     | Request persistent storage; Storage panel explains it; the original CSV/zip can be re-imported with the same UUID                                                                                                               |
| Persisted state from an older app version                                                                         | Crash or wrong view after an update                                    | Versioned preferences and `drift` migrations; invalid values fall back to defaults (§15.4)                                                                                                                                      |
| Stale BLE bond after switching phones or OS reinstall                                                             | Phone fails to reconnect to stick                                      | Hold stick button ≥ 5 s at power-on/wake to clear flash bonds and re-enter open pairing (§3.5)                                                                                                                                  |
| USB-Serial-JTAG logging stalls firmware on battery                                                                | Firmware hangs when unplugged from PC                                  | Configure `esp-println` non-blocking / drop-on-full; enable 5 s hardware watchdog (Phase 1)                                                                                                                                     |

## 📦 14. Libraries

Versions are the latest releases on crates.io / pub.dev as of **2026-12-01** that **work together**. They go into `Cargo.lock` / `pubspec.lock` in Phase 0, and Renovate keeps them current after that (§10). When upgrading, move the esp-rs crates (`esp-hal`, `esp-rtos`, `esp-radio`, `esp-alloc`, `esp-println`, `esp-backtrace`, `esp-bootloader-esp-idf`) **as one set**, because each release pins a narrow `esp-hal` range.

### 14.1 Firmware (`firmware/`, `riscv32imc-unknown-none-elf`)

**Compatibility constraint.** On crates.io, `esp-radio` 0.18.0 still requires `esp-hal ~1.1`, and `esp-rtos` 0.4.0 requires `esp-hal ~1.2`. The only released `esp-radio` for `esp-hal` 1.2 is **`1.0.0-beta.1`** (beta.2 is yanked). It uses `bt-hci` 0.9, so the BLE host must be **`trouble-host` 0.7** (0.8 moved to `bt-hci` 0.10, which only unreleased `esp-radio` on `main` matches). Pin the pre-release exactly (`=1.0.0-beta.1`). Move to `esp-radio` 1.0 + `trouble-host` 0.8 together once `esp-radio` 1.0 is stable.

| Crate                                                                                                                                                       | Version                       | Features / notes                                                                                                 | Used for                                                                                                                        |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------- | ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| [`esp-hal`](https://docs.espressif.com/projects/rust/esp-hal/latest/esp32c3/esp_hal/)                                                                       | 1.2.3                         | `esp32c3`, `unstable` (required by `esp-radio` and `esp-rtos`)                                                   | GPIO, I²C, SPI, ADC1 (battery), RTC/deep sleep and wake sources, USB-Serial-JTAG, timers                                        |
| [`esp-rtos`](https://docs.espressif.com/projects/rust/esp-rtos/latest/esp32c3/esp_rtos/)                                                                    | 0.4.0                         | `esp32c3`, `embassy`, `esp-radio`                                                                                | Scheduler and `embassy-time` driver; replaces the old `esp-hal-embassy`; runs the radio's tasks                                 |
| [`esp-radio`](https://docs.rs/esp-radio/1.0.0-beta.1/esp_radio/)                                                                                            | =1.0.0-beta.1                 | `esp32c3`, `unstable`, `ble` (gateway), `esp-now` (`paired`), `coex` (`paired-master` only). Formerly `esp-wifi` | BLE controller (HCI for TrouBLE) and ESP-NOW                                                                                    |
| [`esp-alloc`](https://docs.rs/esp-alloc/latest/esp_alloc/)                                                                                                  | 0.11.0                        | `esp32c3`                                                                                                        | Small heap required by `esp-radio`; application code stays allocation-free                                                      |
| [`esp-bootloader-esp-idf`](https://docs.rs/esp-bootloader-esp-idf/latest/esp_bootloader_esp_idf/)                                                           | 0.6.0                         | `esp32c3`                                                                                                        | App descriptor that the ESP-IDF 2nd-stage bootloader and `espflash` require                                                     |
| [`esp-backtrace`](https://docs.rs/esp-backtrace/latest/esp_backtrace/)                                                                                      | 0.20.0                        | `esp32c3`, `panic-handler`, `defmt`                                                                              | Panic handler with a backtrace                                                                                                  |
| [`esp-println`](https://docs.rs/esp-println/latest/esp_println/)                                                                                            | 0.18.0                        | `esp32c3`, `jtag-serial`, `defmt-espflash`                                                                       | Logging over USB-Serial-JTAG, decoded by `espflash monitor`                                                                     |
| [`defmt`](https://defmt.ferrous-systems.com/)                                                                                                               | 1.2.0                         | —                                                                                                                | Compact logging (also used by `embedded-test` and `probe-rs`)                                                                   |
| [`embassy-executor`](https://docs.embassy.dev/embassy-executor/)                                                                                            | 0.10.0                        | `defmt`                                                                                                          | Async tasks: IMU polling, BLE, ESP-NOW, button, battery                                                                         |
| [`embassy-time`](https://docs.embassy.dev/embassy-time/)                                                                                                    | 0.5.1                         | `defmt`                                                                                                          | µs timebase, timers, the 50 ms FIFO poll, the 1 s beacon                                                                        |
| [`embassy-sync`](https://docs.embassy.dev/embassy-sync/)                                                                                                    | 0.8.0                         | —                                                                                                                | Channels and signals between tasks (packets, ACKs, button events)                                                               |
| [`embassy-futures`](https://docs.embassy.dev/embassy-futures/)                                                                                              | 0.1.2                         | —                                                                                                                | `select` / `join` in task loops                                                                                                 |
| [`embassy-embedded-hal`](https://docs.embassy.dev/embassy-embedded-hal/)                                                                                    | 0.6.0                         | `single` builds                                                                                                  | Sharing the upstream I²C bus between the IMU and magnetometer drivers behind the switch wrapper                                 |
| [`trouble-host`](https://docs.rs/trouble-host/0.7.0/trouble_host/)                                                                                          | 0.7.0                         | `peripheral`, `gatt`, `security`, `derive`, `defmt`                                                              | BLE GATT peripheral: advertising as `shirotaru-<id>`, Just Works bonding, notifications, `Control` indicate, `Ack` write        |
| [`esp-storage`](https://docs.rs/esp-storage/latest/esp_storage/)                                                                                            | latest matching `esp-hal` 1.2 | `esp32c3`                                                                                                        | Internal flash access for persisting BLE bond keys outside the app image ([§3.5](#35-ble-gatt-profile-advertising-and-bonding)) |
| [`bt-hci`](https://docs.rs/bt-hci/0.9.0/bt_hci/)                                                                                                            | 0.9.x                         | Must match `esp-radio` and `trouble-host`                                                                        | HCI types connecting the `esp-radio` controller and TrouBLE                                                                     |
| [`embedded-hal`](https://docs.rs/embedded-hal/latest/embedded_hal/) / [`embedded-hal-async`](https://docs.rs/embedded-hal-async/latest/embedded_hal_async/) | 1.0.0                         | —                                                                                                                | `I2c` / `SpiDevice` traits under the IMU driver and `ImuRead`                                                                   |
| [`static_cell`](https://docs.rs/static_cell/latest/static_cell/)                                                                                            | 2.1.1                         | —                                                                                                                | `'static` storage for radio, BLE stack and ring buffers without an allocator                                                    |
| [`heapless`](https://docs.rs/heapless/latest/heapless/)                                                                                                     | 0.9.4                         | —                                                                                                                | Fixed-capacity `Vec`/`Deque` in `shirotaru-fw-logic` (ring buffer, beacon history)                                              |
| [`postcard`](https://docs.rs/postcard/latest/postcard/)                                                                                                     | 1.2.0                         | `default-features = false`, `heapless-v0_9` (+ `use-std` only in `shirotaru-fusion`)                             | Wire format in `shirotaru-proto` ([§3](#-3-wire-protocol))                                                                      |
| [`serde`](https://docs.rs/serde/latest/serde/)                                                                                                              | 1.0.229                       | `default-features = false`, `derive`                                                                             | Derives for the `shirotaru-proto` messages                                                                                      |
| [`crc`](https://docs.rs/crc/latest/crc/)                                                                                                                    | 3.4.0                         | —                                                                                                                | CRC-16 frame check in `shirotaru-proto`                                                                                         |
| [`embedded-test`](https://docs.rs/embedded-test/latest/embedded_test/)                                                                                      | 0.7.3                         | `embassy`, `defmt` (dev-dependency)                                                                              | On-hardware tests with `probe-rs` ([§9](#-9-testing-strategy))                                                                  |

**IMU driver: write it in-house** as a small `embedded-hal-async` register driver (~200 lines) behind `ImuRead`. The existing crates do not fit: [`lsm6ds3tr`](https://docs.rs/lsm6ds3tr/latest/lsm6ds3tr/) 0.2.2 is blocking only, supports only the TR-C, and defines the FIFO registers but cannot read the FIFO; `lsm6ds33` is a different chip. Use `lsm6ds3tr` and the ST datasheet as the register reference. The driver needs: `WHO_AM_I` (0x69/0x6A), ODR/full-scale setup, FIFO in continuous mode at 104 Hz, FIFO level and pattern reads, power-down, and INT1 wake-up for the follower.

**Magnetometer drivers and the I²C switch wrapper: also in-house** (~100 lines per chip, ~30 lines for the wrapper), behind `MagRead`. No existing crate fits: [`qmc5883l`](https://crates.io/crates/qmc5883l) 0.0.1 is from 2019, blocking and `embedded-hal` 0.2; [`edrv-hmc5883l`](https://crates.io/crates/edrv-hmc5883l) 0.1.1 is async but HMC5883L-only, rejects any other chip ID, supports only continuous mode and uses `f32`; the `qmc5883p*` crates are a different chip (address 0x2C). [`xca9548a`](https://crates.io/crates/xca9548a) 1.0.0 (TCA/PCA954xA, including the 2-channel 9543A) and [`tca9548`](https://crates.io/crates/tca9548) 0.2.0 are blocking `embedded-hal` only. Use them all as register references.

**Host tools** (not dependencies):

| Tool                                                                       | Version | Used for                                                             |
| -------------------------------------------------------------------------- | ------- | -------------------------------------------------------------------- |
| [`espflash`](https://github.com/esp-rs/espflash/tree/main/espflash#readme) | 4.7.0   | Flashing over USB-C and `espflash monitor` with defmt decoding       |
| [`probe-rs-tools`](https://probe.rs/docs/)                                 | 0.32.0  | Debugging and `embedded-test` runs over the built-in USB-Serial-JTAG |
| [`cargo-deny`](https://embarkstudios.github.io/cargo-deny/)                | latest  | Licence and advisory checks (§10)                                    |

General guide: [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/) and the [`esp-hal` examples](https://github.com/esp-rs/esp-hal/tree/main/examples) (`examples/ble`, `examples/esp-now`). The examples on `main` already use unreleased crate versions; read them from the tag that matches the pinned `esp-hal`.

### 14.2 App: Rust core (`shirotaru-fusion`, `app/rust`)

| Crate                                                                                                                                             | Version                                                           | Features / notes                                                                                                                            | Used for                                                                                                                                                                   |
| ------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`flutter_rust_bridge`](https://cjycode.com/flutter_rust_bridge/)                                                                                 | 2.13.0                                                            | Same version as the Dart package and `flutter_rust_bridge_codegen` ([Phase 0](#phase-0--repository-skeleton-and-toolchain-pinning-12-days)) | Rust ↔ Dart bindings; WASM mode for the web build                                                                                                                          |
| [`nalgebra`](https://docs.rs/nalgebra/latest/nalgebra/)                                                                                           | 0.35.0                                                            | `default-features = false`, `std`                                                                                                           | `UnitQuaternion`, `Rotation3`, `Vector3`: fusion, `R_sb`, per-plane error ([§2.4](#24-thrust-angle-per-plane-error-and-accuracy))                                          |
| [`magcal`](https://crates.io/crates/magcal)                                                                                                       | 0.1.0                                                             | `no_std`, only `libm`; BSD-3-Clause (port of NXP/Freescale `magcal.c`; add the licence to `deny.toml` and keep its upstream NOTICE)         | Hard-iron and soft-iron magnetometer calibration from raw `[i16; 3]` samples (sphere, axis-aligned and ellipsoid solvers) ([§2.5](#25-magnetometers-and-heading-hold))     |
| [`fusion-ahrs`](https://crates.io/crates/fusion-ahrs)                                                                                             | 1.0.1                                                             | `nalgebra-0_35`; MIT; `no_std`, builds for WASM. **Candidate**, chosen or rejected by the Phase 2 spike                                     | Orientation filter with magnetic and acceleration rejection, and the `Bias` gyro-offset estimator ([Phase 2](#phase-2--rust-core-fusion-and-analysis-primitives-45-weeks)) |
| [`postcard`](https://docs.rs/postcard/latest/postcard/), [`serde`](https://docs.rs/serde/latest/serde/), [`crc`](https://docs.rs/crc/latest/crc/) | as in [§14.1](#141-firmware-firmware-riscv32imc-unknown-none-elf) | Through `shirotaru-proto`                                                                                                                   | Decoding stored and live frames                                                                                                                                            |
| [`csv`](https://docs.rs/csv/latest/csv/)                                                                                                          | 1.4.0                                                             | —                                                                                                                                           | CSV export and import ([§7](#-7-data-layer-and-export))                                                                                                                    |
| [`zip`](https://docs.rs/zip/latest/zip/)                                                                                                          | 9.9.0                                                             | `default-features = false`, `deflate` (pure Rust: `zlib-rs` + `zopfli`, builds for `wasm32-unknown-unknown`)                                | Zipped export and import, also on web                                                                                                                                      |
| [`serde_json`](https://docs.rs/serde_json/latest/serde_json/)                                                                                     | 1.0.154                                                           | —                                                                                                                                           | `…_meta.json`                                                                                                                                                              |
| [`thiserror`](https://docs.rs/thiserror/latest/thiserror/)                                                                                        | 2.0.21                                                            | —                                                                                                                                           | Error types that cross the bridge                                                                                                                                          |
| [`proptest`](https://docs.rs/proptest/latest/proptest/)                                                                                           | 1.12.0                                                            | dev-dependency                                                                                                                              | Property tests on malformed frames and CSV round-trip                                                                                                                      |
| [`approx`](https://docs.rs/approx/latest/approx/)                                                                                                 | 0.5.1                                                             | dev-dependency (`nalgebra` implements its traits)                                                                                           | Float and quaternion assertions in the fusion tests                                                                                                                        |

**Written in-house in `shirotaru-fusion`** (small, and the available crates do not fit):

- **Combiner, trust gate and drift detector.** The two-end combination (centre force, angular rate, combined magnetic field) and the gates in front of the filter are in-house. The filter itself is `fusion-ahrs`, an in-house Mahony MARG, or an in-house ESKF, decided by the Phase 2 spike. With the ESKF, `σ_yaw` comes from its covariance and the drift detector reduces to thresholding it.
- **Kalman filter crates (candidate C; none is adopted as a dependency by default).** The Rust crates were checked on crates.io on 2026-12-02 (manifests and descriptions, not the code):

  | Crate                                                                                                              | Version                         | What it is                                                                                                                                                                                                                           | Fit                                                                            |
  | ------------------------------------------------------------------------------------------------------------------ | ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------ |
  | [`minikalman`](https://crates.io/crates/minikalman)                                                                | 0.9.1 (MIT OR Apache-2.0)       | Allocation-free KF, EKF, UKF, square-root and smoothers; `no_std`; optional `nalgebra` feature, but pinned to `nalgebra` 0.33 (our 0.35 would give two nalgebra versions), so use it **without** that feature or only as a reference | The best generic building block; the attitude model and Jacobians are ours     |
  | [`eskf`](https://crates.io/crates/eskf)                                                                            | 0.2.0 (2021, MIT OR Apache-2.0) | Error-state navigation filter (attitude, position, velocity); depends on `nalgebra` 0.25                                                                                                                                             | Right structure, too old to depend on; reference for the error-state equations |
  | [`kalman_filters`](https://crates.io/crates/kalman_filters)                                                        | 1.0.2 (MIT)                     | Collection (EKF, UKF, information filter); `nalgebra` 0.34 optional                                                                                                                                                                  | Generic, no attitude model                                                     |
  | [`fusion-nav`](https://crates.io/crates/fusion-nav)                                                                | 0.1.0 (Oct 2026)                | `no_std` 15-state ESKF for inertial navigation                                                                                                                                                                                       | Navigation-oriented and very young (11 downloads); not for attitude-only       |
  | [`kfilter`](https://crates.io/crates/kfilter) 0.5.1, [`typed-kalman`](https://crates.io/crates/typed-kalman) 0.1.1 |                                 | `no_std` KF/EKF                                                                                                                                                                                                                      | Generic                                                                        |

  Background for the maths: the [Kalman filter](https://en.wikipedia.org/wiki/Kalman_filter) and its extended form; for quaternion attitude, the multiplicative or error-state formulation (Solà, _Quaternion kinematics for the error-state Kalman filter_, 2017).

  Not chosen for the filter: [`ahrs`](https://docs.rs/ahrs/latest/ahrs/) 0.8 (depends on `nalgebra` 0.34), `uf-ahrs` 0.3 (needs Rust 1.91), `sensor-fusion` 0.1.16 (Madgwick and Mahony for attitude; its Kalman filters are for altitude and position). [`world_magnetic_model`](https://crates.io/crates/world_magnetic_model) 1.2025.0 may be used in tests to sanity-check the expected field magnitude and dip; declination is irrelevant because the room frame is defined by shomen.

- **LTTB and 3D Ramer–Douglas–Peucker.** The [`lttb`](https://docs.rs/lttb/latest/lttb/) crate has not been updated since 2020, and both algorithms are a few dozen lines.

### 14.3 App: Flutter (`app/`)

The Flutter SDK version is pinned in `.fvmrc`. The SDK packages `flutter_localizations` (gen-l10n, [§8](#-8-audio-clip-catalogue)), `flutter_test` and `integration_test` come with it.

| Package                                                                                            | Version        | Platforms    | Used for                                                                                                                                                                                 |
| -------------------------------------------------------------------------------------------------- | -------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`flutter_rust_bridge`](https://pub.dev/documentation/flutter_rust_bridge/latest/)                 | 2.13.0         | all          | Runtime of the generated bindings                                                                                                                                                        |
| [`flutter_riverpod`](https://pub.dev/documentation/flutter_riverpod/latest/)                       | pin in Phase 0 | all          | State management and dependency injection ([§15.12](#1512-flutter-software-architecture-app))                                                                                            |
| [`web`](https://pub.dev/documentation/web/latest/)                                                 | pin in Phase 0 | Web          | JS interop for browser OPFS (`WebFileStore`) and `navigator.storage.persist()` ([§7.2](#72-sqlite-schema-drift-soft-delete-and-filestore))                                               |
| [`universal_ble`](https://pub.dev/documentation/universal_ble/latest/)                             | 3.4.2          | Android, iOS | **BLE client, first candidate** (BSD-3). Scan, connect, MTU, notifications, writes. The Phase 3 reconnection test decides                                                                |
| [`flutter_reactive_ble`](https://pub.dev/documentation/flutter_reactive_ble/latest/)               | 5.6.0          | Android, iOS | **BLE client, fallback candidate** (BSD-3)                                                                                                                                               |
| [`fl_chart`](https://pub.dev/documentation/fl_chart/latest/)                                       | 1.3.2          | all          | 2D charts, `FlTransformationConfig` zoom and pan (Phase 5)                                                                                                                               |
| [`vector_math`](https://pub.dev/documentation/vector_math/latest/)                                 | 2.4.4          | all          | Projection for the 3D `CustomPainter` ([§4](#-4-visual-design-system-monochrome-simple-stick-recognisable))                                                                              |
| [`flutter_soloud`](https://pub.dev/documentation/flutter_soloud/latest/)                           | 5.4.3          | all          | Synthesised cue beep (waveform) and MP3 clips ([§8](#-8-audio-clip-catalogue))                                                                                                           |
| [`drift`](https://pub.dev/documentation/drift/latest/)                                             | 2.35.4         | all          | SQLite database for session metadata, presets, timing drafts and view state ([§7](#-7-data-layer-and-export), [§15.11](#1511-data-additions-required-by-the-ui)), with schema migrations |
| [`drift_flutter`](https://pub.dev/documentation/drift_flutter/latest/)                             | 0.3.1          | all          | Opens the database per platform: native SQLite on mobile, SQLite WASM on OPFS/IndexedDB on web (ship `sqlite3.wasm` and the drift worker in `web/`)                                      |
| [`path_provider`](https://pub.dev/documentation/path_provider/latest/)                             | 2.1.6          | Android, iOS | Folder for the binary session files                                                                                                                                                      |
| [`shared_preferences`](https://pub.dev/documentation/shared_preferences/latest/)                   | 2.5.6          | all          | The versioned preferences document: settings and global UI state ([§15.4](#154-persistence-and-continue-where-i-left-off))                                                               |
| [`go_router`](https://pub.dev/documentation/go_router/latest/)                                     | 18.1.5         | all          | Routes and deep links from [§15.3](#153-urls-and-routes), path URLs on web                                                                                                               |
| [`uuid`](https://pub.dev/documentation/uuid/latest/)                                               | 4.6.0          | all          | UUID v4 for sessions, presets and drafts                                                                                                                                                 |
| [`wakelock_plus`](https://pub.dev/documentation/wakelock_plus/latest/)                             | 1.8.2          | Android, iOS | Keeps the screen on while Live is visible (D22)                                                                                                                                          |
| [`share_plus`](https://pub.dev/documentation/share_plus/latest/)                                   | 13.3.1         | all          | Export through the share sheet (Phase 5)                                                                                                                                                 |
| [`file_picker`](https://pub.dev/documentation/file_picker/latest/)                                 | 13.4.1         | all          | CSV/zip import, including the web viewer                                                                                                                                                 |
| [`permission_handler`](https://pub.dev/documentation/permission_handler/latest/)                   | 13.0.2         | Android, iOS | Runtime permissions for Bluetooth and notifications (Phase 3)                                                                                                                            |
| [`flutter_foreground_task`](https://pub.dev/documentation/flutter_foreground_task/latest/)         | 11.0.3         | Android      | Foreground service of type `connectedDevice` (+ `mediaPlayback`)                                                                                                                         |
| [`flutter_local_notifications`](https://pub.dev/documentation/flutter_local_notifications/latest/) | 23.0.4         | Android, iOS | Long-press call-back notification: high priority on Android, time-sensitive on iOS (Phase 4)                                                                                             |
| [`intl`](https://pub.dev/documentation/intl/latest/)                                               | 0.20.3         | all          | gen-l10n messages; number and date formatting                                                                                                                                            |
| [`mocktail`](https://pub.dev/documentation/mocktail/latest/)                                       | 1.0.5          | dev          | Mocking the Rust bridge and BLE behind Dart interfaces ([§9](#-9-testing-strategy))                                                                                                      |
| [`flutter_lints`](https://pub.dev/documentation/flutter_lints/latest/)                             | 6.0.0          | dev          | `flutter analyze` rules                                                                                                                                                                  |

- **Not chosen:** [`flutter_blue_plus`](https://pub.dev/packages/flutter_blue_plus) 2.x is technically a good fit, but it is under its own [FlutterBluePlus License](https://github.com/chipweinberger/flutter_blue_plus/blob/master/LICENSE.md), which requires a commercial licence for for-profit use. Use it only if both BSD candidates fail the reconnection test and the licence is acceptable. `sqlite3_flutter_libs` is end-of-life (`drift_flutter` only pulls in its empty `+eol` stub; `sqlite3` 3.x bundles SQLite itself). `sqflite` is replaced by `drift` because web now persists data (D19). `flutter_adaptive_scaffold` is not used; a small in-house `AdaptiveScaffold` covers §15.5. `archive` is not needed because zipping happens in Rust.
- Live BLE on web is out of scope ([§1.3](#13-target-platforms)), so the BLE, foreground-service and notification packages are used behind conditional imports and are never loaded on web. Storage (`drift`) runs on every platform, including web ([§15.4](#154-persistence-and-continue-where-i-left-off)).

## 🖥️ 15. App UI Specification

This section specifies the app's screens, navigation, URLs, reusable components, responsiveness, accessibility and usability. It builds on the tokens in [§4](#-4-visual-design-system-monochrome-simple-stick-recognisable) and the flows in Phases 3–6.

### 15.1 Principles

1. **Glanceable from 2–3 m.** During practice the phone lies on the floor or a bench. Live and drill screens show their key numbers in **≥ 48 sp** type and work without touching the phone (stick button + audio).
2. **Stick-button first, touch second.** Every session flow can be completed with the stick button alone (Phase 4). Touch controls duplicate the button; they never replace it.
3. **Every feature ≤ 2 taps from its top-level destination**, and every place has a URL ([§15.3](#153-urls-and-routes)).
4. **Nothing is forgotten.** Every setting, filter, selection, zoom and draft survives an app restart ([§15.4](#154-persistence-and-continue-where-i-left-off)).
5. **One component per concept.** A thing that appears twice is a shared widget ([§15.6](#156-reusable-components)).
6. **Accessible by default:** WCAG 2.2 AA, with large hit areas ([§15.8](#158-accessibility)).
7. **Prepared for profiles and cloud, not built for them.** IDs and URLs are owner-agnostic now ([§15.3](#153-urls-and-routes)).

### 15.2 Information architecture and navigation

**Top-level destinations** (the navigation bar/rail):

| Destination  | Contains                                                                                                                    | Web    |
| ------------ | --------------------------------------------------------------------------------------------------------------------------- | ------ |
| **Live**     | Connection status, live 3D stick, mode picker (free / thrust drill / follow a path), record and stop                        | hidden |
| **Sessions** | The list of recordings, import, session detail (overview, 3D replay, chart, next-session timing, lineage)                   | ✓      |
| **Charts**   | The chart workspace: any series, overlay of several sessions, X-Y scatter, saved presets                                    | ✓      |
| **Stick**    | Connection, battery, firmware, **zero reset** (session-zero), floor-zero calibration, **magnetic calibration**, diagnostics | hidden |
| **Settings** | All settings, grouped and searchable; About and Help are linked from here and from the app-bar menu                         | ✓      |

**Secondary panels** (not in the nav bar, each with its own URL): Welcome / first run, Import, Drill presets, About, Licences, Help (glossary, frame diagram, button guide), Diagnostics, Storage, and the not-found / not-on-this-device page.

**Always-visible status.** The app bar carries the shared `StatusStrip` (connection, battery, sync quality in `paired`). While a recording runs, a **recording bar** (`● 03:12 · Stop`) stays pinned on every screen, so leaving Live never hides that recording is on. Tapping it returns to Live.

**Leaving Live while recording** does not stop the recording ([Phase 4](#phase-4--calibration-session-flows-live-view-audio-3-weeks)): rendering pauses and recording, cues and warnings continue.

### 15.3 URLs and routes

Routing uses `go_router` with **path URLs on web** (`usePathUrlStrategy`). The web host therefore needs an SPA fallback to `index.html` in addition to COOP/COEP (Phase 3). The same paths are used on mobile; they can later be opened from `https://<host>/…` links through Android App Links / iOS Universal Links (not in scope now).

**Rules:**

- Every persisted entity has a **UUID v4** created on the device: sessions, chart presets, drill presets and timing drafts. URLs contain **only IDs and view parameters**, never file paths, row numbers or data.
- **Owner-agnostic resource URLs (decision D18).** A session is always `/sessions/<uuid>`, whoever owns it. When profiles and cloud arrive, only **list** routes gain an owner scope (`/u/<profileId>/sessions`). `/u/` is reserved now. Existing session links keep working because the UUID alone identifies the session.
- **Precedence for view state:** URL parameters → the per-entity saved view state → global defaults. A URL without parameters therefore opens the view exactly as it was last left.
- **Unknown or invalid parameters are ignored, not fatal.** Old links keep working after the UI changes.
- **Every screen has a "Copy link" action.** On mobile it copies the path (usable once cloud exists); on web it copies the full URL.

| Route                             | Screen                                                                                        | Parameters (all optional)                                                                                                                                                       | Web |
| --------------------------------- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --- |
| `/`                               | Redirect: last route, else `/welcome` (first run), else `/live` (mobile) or `/sessions` (web) | —                                                                                                                                                                               | ✓   |
| `/welcome`                        | First run                                                                                     | `step`                                                                                                                                                                          | ✓   |
| `/live`                           | Live view                                                                                     | `mode=free\|drill\|follow`, `preset=<uuid>` (drill), `follow=<sessionId>`                                                                                                       | —   |
| `/drills`, `/drills/:presetId`    | Drill preset list and editor                                                                  | —                                                                                                                                                                               | —   |
| `/sessions`                       | Session list                                                                                  | `q`, `mode`, `from`, `to` (ISO dates), `minDur`, `gaps`, `lineage=<rootId>`, `sort` (e.g. `-date`), `group=day\|week\|none`                                                     | ✓   |
| `/sessions/import`                | Import CSV / zip                                                                              | —                                                                                                                                                                               | ✓   |
| `/sessions/:sessionId`            | Session overview                                                                              | —                                                                                                                                                                               | ✓   |
| `…/:sessionId/replay`             | 3D replay                                                                                     | `t` (s since session-zero), `speed`, `cam=top\|front\|side\|user\|free`, `trail=on\|off`, `ghost=on\|off`                                                                       | ✓   |
| `…/:sessionId/chart`              | Chart workspace with this session                                                             | as `/charts`                                                                                                                                                                    | ✓   |
| `…/:sessionId/timing`             | Next-session timing editor                                                                    | `seg` (selected segment)                                                                                                                                                        | ✓   |
| `…/:sessionId/lineage`            | Lineage (chain/tree of follow-ups)                                                            | —                                                                                                                                                                               | ✓   |
| `/charts`                         | Chart workspace                                                                               | `s=<uuid>,<uuid>…` (≤ 4), `preset=<uuid>`, `x=time\|<seriesKey>`, `y=<seriesKey>,…`, `tips=separate\|combined\|both`, `frame=body\|room`, `align=zero\|warp`, `from`, `to`, `t` | ✓   |
| `/charts/presets/:presetId`       | Workspace with a preset applied                                                               | as `/charts`                                                                                                                                                                    | ✓   |
| `/stick`                          | Stick panel                                                                                   | —                                                                                                                                                                               | —   |
| `/stick/zero`                     | Zero reset (session-zero)                                                                     | `return=<route>` (the drift banner returns to the recording)                                                                                                                    | —   |
| `/stick/floor-zero`               | Floor-zero calibration wizard                                                                 | `step`                                                                                                                                                                          | —   |
| `/stick/mag-cal`                  | Magnetic calibration wizard (coverage, fit, axis check)                                       | `step`, `return=<route>`                                                                                                                                                        | —   |
| `/stick/diagnostics`              | Link quality, gaps, sync, bus and magnetometer errors                                         | —                                                                                                                                                                               | —   |
| `/settings`, `/settings/:section` | Settings                                                                                      | `q` (settings search)                                                                                                                                                           | ✓   |
| `/about`, `/about/licenses`       | About, licences                                                                               | —                                                                                                                                                                               | ✓   |
| `/help`, `/help/:topic`           | Help and glossary                                                                             | —                                                                                                                                                                               | ✓   |
| `/u/:profileId/…`                 | **Reserved** for future profile-scoped lists                                                  | —                                                                                                                                                                               | —   |
| _anything else_                   | Not found                                                                                     | —                                                                                                                                                                               | ✓   |

A **series key** is a stable, readable string `<end>.<quantity>.<axis>`, e.g. `red.accel_si.x`, `blue.gyro_raw.mag`, `stick.plane_err.xz`. Keys are part of the URL and preset format; renaming one requires an alias.

A session URL that does not resolve shows **"Not on this device"** with an **Import** action. Later, the same screen can offer "Sign in to load from cloud". The resolution goes through a `SessionRepository` interface; `LocalSessionRepository` is the only implementation now.

### 15.4 Persistence and "continue where I left off"

**What is remembered** (on every platform, including web, decision D19):

| Kind                  | Examples                                                                                                     | Store                                              |
| --------------------- | ------------------------------------------------------------------------------------------------------------ | -------------------------------------------------- |
| Settings              | margin %, volume, thresholds, language, theme, units, battery warning level, remembered gateway              | `shared_preferences`, one versioned JSON document  |
| UI state (global)     | last route, list filters/sort/grouping/search, nav rail expanded, pane split sizes, dismissed hints          | `shared_preferences`, same document                |
| Per-entity view state | per session: replay cursor, speed, camera, trail/ghost toggles, last tab; per chart workspace: series, range | `drift` table `view_state(entity_id, json)`        |
| Entities              | sessions (metadata), raw frames, chart presets, drill presets, timing drafts, lineage                        | `drift`; raw frames in files (mobile) / OPFS (web) |
| Drafts                | unsaved session name and notes, timing edits                                                                 | auto-saved to `drift` as you type (debounced)      |

**Rules:**

- **Write-through, debounced** (≈ 300 ms) and flushed on `AppLifecycleState.paused`/`hidden`. No "Save" button for settings or view state.
- **On start the app reopens the last route** with its saved view state, list scroll position and selection. Android process death is covered by the same mechanism, so `RestorationMixin` is not needed.
- **Exception: recording.** Restarting the app never automatically resumes or starts a recording. If it was killed while recording, recover the append-only file (§7.1) and open Live without recording. Offer **Resume** or **Save as interrupted** if the same gateway reconnects with the same `boot_id` and the user can confirm within **30 s of the last data progress**. If the window expires, the gateway rebooted, or the user declines, save the recovered session as **interrupted** and show a notice linking to it. Auto-reconnecting to the remembered stick is allowed (setting, default on); it does not resume the session by itself.
- **Schema versioning.** The preferences document has `"v": n` and migration functions; `drift` has schema migrations. An unknown or invalid value falls back to its default and is logged; it never crashes the app.
- **"Reset settings to defaults"** and **"Clear UI state"** are separate actions in Settings › Data. Neither deletes sessions.
- **Web storage** is per browser and origin. The Storage panel shows usage, requests persistent storage (`navigator.storage.persist()`) and explains that clearing site data deletes the imported sessions.

### 15.5 Responsive layout

Breakpoints follow the Material 3 **window size classes** and live in one `Breakpoints` class. Layout decisions use the available width (`LayoutBuilder` / `MediaQuery.sizeOf`), **never the platform**.

| Class       | Width (dp) | Navigation            | Panes                                                                                      |
| ----------- | ---------- | --------------------- | ------------------------------------------------------------------------------------------ |
| Compact     | < 600      | Bottom navigation bar | One pane. Session detail uses tabs. Chart series picker and filters open as bottom sheets. |
| Medium      | 600–839    | Navigation rail       | One pane, wider. Pickers are side sheets.                                                  |
| Expanded    | 840–1199   | Navigation rail       | **List–detail**: session list beside the detail. Replay and chart side by side.            |
| Large       | 1200–1599  | Rail with labels      | Three panes where useful: list · 3D replay · chart, with a shared cursor.                  |
| Extra-large | ≥ 1600     | Rail with labels      | As Large; the chart grows, side panels keep a maximum width.                               |

- **Minimum supported width 320 dp**, both orientations. Phone landscape uses the rail.
- **Reading pages** (Settings, About, Help) have a maximum content width of ~720 dp; charts and 3D always fill the space.
- **Text scaling up to 200 %** without clipping or overlap: no fixed heights around text, and rows wrap instead of truncating labels that carry meaning.
- Pane splits are draggable on expanded+, have keyboard and numeric alternatives, and are remembered.
- A small `AdaptiveScaffold` widget is written in-house; the `flutter_adaptive_scaffold` package is not used.
- **Golden test matrix:** widths 360, 600, 840, 1280 and 1920 × light/dark × text scale 1.0/2.0 for key screens.

### 15.6 Reusable components

All components take colours only from the theme tokens, carry semantics labels, meet the [§15.8](#158-accessibility) target sizes, have widget and golden tests, and **trigger no haptics** (D34): tappable components set `enableFeedback: false` (Material `InkWell`, `ListTile`, `IconButton` vibrate on long-press on Android by default), and switches and pickers use non-adaptive Material variants that make no `HapticFeedback` call. Screens are composed from them.

| Component                                   | Used in                                          | Notes                                                                                                                                                                     |
| ------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `AdaptiveScaffold`                          | all                                              | Bar / rail / labelled rail by width; hosts `StatusStrip` and the recording bar                                                                                            |
| `StatusStrip`                               | app bar                                          | Connection state, battery, sync quality (`paired`), **heading source (magnetic / gyro only)**; each chip opens `/stick`                                                   |
| `RecordingBar`                              | all, while recording                             | Elapsed time, mode, Stop; pinned                                                                                                                                          |
| `AppBanner`                                 | Live, Replay, Stick                              | Drift, link stalled, low battery, follower missing, "not on this device". Icon + text + one action; non-blocking                                                          |
| `EndBadge` / `EndLegend`                    | everywhere ends appear                           | Colour **plus** a localised letter (R/B, P/S, 赤/青) and a marker (● red end, ○ blue end). Colour is never the only cue                                                   |
| `Stick3DView`                               | Live, Replay, Timing editor                      | The `CustomPainter` from §4; camera presets, orbit/zoom, reset; optional trail and **ghost** (reference pose as an outline)                                               |
| `TimeScrubber`                              | Replay, Timing editor, Charts                    | Play/pause, speed 0.25–2×, frame step, gap hatching, markers (re-zero, button presses)                                                                                    |
| `ChartPanel`                                | Charts, session Chart tab                        | `fl_chart` wrapper: series styling rules ([§15.7.5](#1575-charts-charts)), two Y-axes, gap hatching, cursor, pinch/scroll zoom                                            |
| `RangeSelector`                             | Charts, Replay                                   | Draggable handles **and** numeric from/to fields                                                                                                                          |
| `SeriesPicker`                              | Charts                                           | Session × end × quantity × axis matrix, with the tips mode (separate / combined / both) and frame toggles; shows unit, enforces the caps with an explanation              |
| `PlaneErrorBars`                            | Live (drill/follow), Replay                      | XY/XZ/YZ error against the margin; "on target" text, not only colour                                                                                                      |
| `AccuracyControl`                           | Live, Settings, Drill editor, Timing             | Margin slider presented as accuracy % (D11), with the degree value; warns when the margin is below twice the yaw uncertainty `σ_yaw` (below what the sensors can resolve) |
| `BigActionButton`                           | Live, Zero reset, Floor-zero                     | ≥ 72 dp; record/stop/confirm                                                                                                                                              |
| `SessionTile`                               | Sessions list, lineage, pickers                  | Date, duration, mode icon + text, name, accuracy summary, lineage position, gap/interrupted/imported flags                                                                |
| `FilterBar`                                 | Sessions list, session pickers                   | Search, filter chips, sort, grouping; state mirrored in the URL                                                                                                           |
| `CheckList`                                 | Floor-zero, Zero reset, Mag calibration, Welcome | Live pass/fail rows with icon + text and the fix ("tilted 4° — lay the button face up")                                                                                   |
| `MagCoverageView`                           | Mag calibration                                  | `CustomPainter` sphere with `vector_math`: which field directions each end has covered, `EndBadge` per end, coverage percentage as text too                               |
| `StepFlow`                                  | Welcome, Floor-zero                              | Step indicator, Back/Next, resumable via `step`                                                                                                                           |
| `TimingEditor`                              | Session › Timing                                 | Warp knots on a timeline **and** an equivalent segment table with numeric fields                                                                                          |
| `LineageView`                               | Session › Lineage, overview                      | Chain/tree of follow-ups with accuracy per attempt                                                                                                                        |
| `SettingTile` (switch, slider, choice, nav) | Settings, inline settings                        | Label, current value, help text; the same tile can be embedded in a screen as a shortcut                                                                                  |
| `UnitValue`, `DurationText`, `DateText`     | everywhere                                       | Locale-aware formatting and the unit setting; consistent decimals                                                                                                         |
| `EmptyState`, `ErrorState`, `LoadingState`  | everywhere                                       | Explains what happened and offers the next action                                                                                                                         |
| `UndoSnackBar`                              | delete, reset, remove from overlay               | 10 s undo instead of a confirmation dialog                                                                                                                                |
| `CopyLinkButton`                            | every detail screen                              | Copies the canonical URL                                                                                                                                                  |
| `ShortcutHelp`                              | web/desktop                                      | `?` shows keyboard shortcuts                                                                                                                                              |

### 15.7 Screens

#### 15.7.1 Live (`/live`)

- **Compact:** the `StatusStrip` on top, `Stick3DView` filling the middle, a large info row (elapsed time, mode, and accuracy or the worst plane error), then the mode picker and `BigActionButton` at the bottom, within thumb reach.
- **Expanded+:** the 3D view on the left; a side panel with mode, target, `PlaneErrorBars` and the button.
- **Modes:** _Free_ (record only), _Thrust drill_ (pick a preset; edit in `/drills`), _Follow a path_ (pick any reference session or one of its named scoring presets). In Follow mode the 3D view shows the **ghost** of the time-warped reference next to the live stick, plus a progress bar along the path.
- **States:** not connected (a connect card with one action), connecting, handshake failed (update firmware), connected-idle, recording, degraded (banner), stick sleeping. Banners: link stalled, low battery, **magnetic disturbance, heading hold paused** (non-blocking, clears itself), drift suspected (only when the magnetometer cannot hold the heading). The `StatusStrip` shows the heading source, and `PlaneErrorBars` mark the yaw uncertainty `σ_yaw` as a tick on the XY bar.
- **Stop from the UI** asks for confirmation in a bottom sheet with "Stop and save" as the default; a click on the stick button stops directly. A stopped recording is always saved, never discarded silently.
- **Screen wake lock** (`wakelock_plus`) is held while Live is visible and released when leaving it (decision D22). It is a setting, default on.

#### 15.7.2 Sessions list (`/sessions`)

- **Every recording is a session**, including every attempt that follows an earlier path (decision D21). Sessions are grouped by day (or week, or none) and sorted newest first by default.
- **Filters:** free text (name, notes), mode, date range, minimum duration, has gaps, interrupted, lineage ("everything that follows X"). Filters are chips, mirrored in the URL and remembered.
- **Row actions:** open; long-press or checkbox for multi-select → **Compare in charts** (≤ 4), **Export**, **Delete** (with undo).
- **Expanded+:** list–detail, so selecting a row opens the overview beside the list without losing the list scroll position.
- **Empty states:** mobile → "Record your first session" (→ Live); web → "Import a CSV or zip" with drag-and-drop.

#### 15.7.3 Session detail (`/sessions/:id`)

The header shows an editable name, date, duration, mode, accuracy, flags and "follows ‹session›" as a link. If the reference is unavailable, show "Reference not on this device" with an Import action, and continue showing any saved results. Tabs (compact) or panes (expanded+):

- **Overview:** summary metrics, notes (auto-saved), gaps, degraded-heading intervals, re-zero markers and any kata reference pauses, firmware/app version, actions (Follow this path → Live, Export, Copy link, Delete).
- **Replay:** `Stick3DView` + `TimeScrubber`. Camera presets: _front_ (from shomen), _user_ (from behind the user), _side_, _top_, free orbit. The trail is labelled "approximate tip path" (§2.3). Separately label the whole replay as approximate for a CSV imported without metadata. For a follow-up session, the ghost shows the path it followed when the reference is available.
- **Chart:** `ChartPanel` with this session pre-selected ([§15.7.5](#1575-charts-charts)).
- **Next-session timing (`/timing`):** the warp editor for **the next session that follows this one**. The reference timeline is split into segments; each segment has a **speed** (0.5–2×, "slower here, faster here") and an optional **accuracy** override. Knots can be dragged on the timeline, or the same values edited in the segment table. Preview plays the warped ghost. Edits are a draft saved automatically; a follow-up session **stores a frozen copy** of the timing it used. "Reset to 1×" returns the timing to the recording's original pace.
- **Movement scoring presets:** from the reference session, save named presets with checkboxes for the five scoring aspects, a timing warp and suggested beats that can be edited. Select one to launch Follow a path, or follow directly with defaults and the session's timing draft. A follow-up shows the per-aspect results and keeps the settings it used.
- **Lineage:** the chain/tree from the root recording through all attempts. Any attempt can itself become the path for the next one, so the lineage can branch. Each node shows its date and accuracy, and **Compare** overlays any of them in Charts.

#### 15.7.4 Stick (`/stick`) and zero reset

- **Stick panel:** connection card (state, name `shirotaru-<id>`, Connect / Disconnect / Forget), battery, firmware and protocol versions, topology, IMU and magnetometer part per end, fitted optional pins, sync quality (`paired`), last floor-zero date. A **magnetometer card per end**: chip, range and ODR, field magnitude (µT), dip angle, calibration age and quality, and a "Refine from recent sessions" suggestion when stored sessions give better coverage. Links: **Zero reset**, **Floor-zero calibration**, **Magnetic calibration**, **Diagnostics**.
- **Zero reset (`/stick/zero`):** a single screen with large text: "Hold the stick still in the start pose" (it sets the heading here), a `CheckList` (still, level where relevant, gyro bias captured, field consistent with floor-zero), progress, and done. When Auto session-zero is enabled and the field check passes, it completes after ~2 s of stillness; otherwise confirm with a stick click while still. When it is opened from the drift banner, it returns to the recording (`return=`).
- **Floor-zero (`/stick/floor-zero`):** a `StepFlow` (pose instructions with a diagram → live §2.2 checks, including the magnetic-field check → "red points at shomen" confirmation → saved). Each failed check says how to fix it.
- **Magnetic calibration (`/stick/mag-cal`):** a `StepFlow`: "Wave the stick through every orientation for ~30 s, away from steel and electronics" → live `MagCoverageView` for both ends and progress → fit and `CheckList` (coverage, spread, overflow, axis check) with a before/after X-Y scatter (the chart workspace's scatter) → Apply or Discard. Stored per stick; returns to `return=` when opened from another flow.
- **Diagnostics:** link RSSI, packets/s, ACK lag, gaps, sync residual (`paired`), IMU and magnetometer bus error counters, magnetometer skipped-sample and overflow counters, field magnitude and trust over time, and a "Copy diagnostics" action.

#### 15.7.5 Charts (`/charts`)

One chart per view (stacked charts are not in scope, decision D20), linked to the 3D replay cursor when a single session is shown.

- **Series (any value set):** for each session, end (red, blue, or stick-level) × quantity × axis. Quantities: accelerometer and gyroscope in raw counts or SI, magnetometer in raw counts or µT, orientation (roll/pitch/yaw), yaw uncertainty, tip angular velocity, acceleration magnitude, per-plane error (XY/XZ/YZ) and accuracy against the target. Axis: X, Y, Z or magnitude.
- **X-axis:** time (s since session-zero) **or any series** (X-Y scatter). Scatter also works across overlaid sessions, using the chosen alignment.
- **Overlay:** up to **4 sessions**. Alignment: **session-zero**, or **warp** (map the follow-up onto its reference's timeline; only within one lineage), plus a manual offset.
- **Styling rules:**
  - One session: **colour = end** (red/blue), **line style = axis** (solid X, dashed Y, dotted Z, thick magnitude). **Combined** series use `onSurface` with no end marker.
  - Overlay: **colour = session**, using four overlay tints (below), and **end = marker** (● red end, ○ blue end, no marker for combined). Line style is still the axis. The legend always spells out session, end (or "combined") and axis in text.
- **Limits** (explained in the picker when hit): at most **8 visible traces total**, counting each plotted overlay trace separately; at most **2 Y-axes** (two different units), and a series with a third unit is rejected with a message; at most 4 overlaid sessions. Raw counts and SI values of the same quantity count as different units.
- **Tips: separate / combined / both (D24, C12).** New workspaces default to **Combined** unless Settings › Charts overrides it. The workspace mode can also be saved in presets and specified via `tips=` in the URL:
  - **Separate:** red and blue series as picked.
  - **Combined:** the end dimension in the `SeriesPicker` collapses to "stick"; each picked tip series is replaced by its combined equivalent (`red.accel_si.x` → `stick.accel_si.x`), and the series count drops accordingly. Raw counts have no combined form; they are hidden with a note ("raw counts are per sensor").
  - **Both:** combined plus the tips, for comparison (counts against the 8-series limit).
  - The calculations are done in `shirotaru-fusion` ([Phase 2](#phase-2--rust-core-fusion-and-analysis-primitives-45-weeks), "Combined tips"); Dart only selects and draws.

  | Combined quantity (key)                                                             | Meaning                                                                                                                                                                             | Frame option          |
  | ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------- |
  | `stick.accel_si.{x,y,z,mag}`                                                        | Specific force at the **stick centre**: mean of both accelerometers in the body frame. Rotation terms cancel because the IMUs sit at ±88 cm.                                        | body                  |
  | `stick.lin_accel.{x,y,z,mag}`                                                       | **Movement** of the centre: centre acceleration rotated to the room frame with gravity removed                                                                                      | room (default) / body |
  | `stick.gyro_si.{x,y,z,mag}`                                                         | Angular rate of the stick: mean of both gyroscopes in the body frame (same rigid-body rotation, √2 less noise)                                                                      | body (default) / room |
  | `stick.ang_accel.{x,y,z,mag}`                                                       | Angular acceleration: low-pass derivative of the combined angular rate                                                                                                              | body / room           |
  | `stick.tip_speed.mag`                                                               | Tip speed around the centre, \|ω × r\| with r = 91 cm (equal for both tips)                                                                                                         | —                     |
  | `stick.tip_disagreement.mag`                                                        | Gyroscope disagreement between the tips; ~0 for a healthy rigid stick. Diagnostic, also feeds the drift detector                                                                    | —                     |
  | `stick.mag_si.{x,y,z,mag}`                                                          | Magnetic field at the **stick centre** in µT: mean of both calibrated magnetometers in the body frame; a linear field gradient cancels ([§2.5](#25-magnetometers-and-heading-hold)) | body                  |
  | `stick.mag_disagreement.mag`, `stick.mag_dip`, `stick.mag_trust`, `stick.yaw_sigma` | Half-difference of the two magnetometers (disturbance meter), angle between field and gravity, trust score 0–1, yaw uncertainty                                                     | —                     |
  | `stick.orientation.*`, `stick.plane_err.*`, `stick.accuracy`                        | Already stick-level; unchanged                                                                                                                                                      | —                     |
  - **Frame:** combined vector quantities offer a frame choice (`frame=body|room`); room-frame values use the fused orientation and the floor-zero calibration.
  - **Gaps and saturation:** a combined sample exists only where **both** tips have data; a gap on either tip is a gap in the combined series. Samples where either accelerometer or gyroscope is at full scale are marked as clipped (a dotted segment) instead of being averaged silently.

- **Presets:** save the current series/X/alignment as a named preset (UUID). Presets are listed in the workspace, are reusable on any session set, and open at `/charts/presets/<uuid>`.
- **Accessible alternative:** a **Data table** toggle shows the visible series as a table of values at the cursor, and a text summary (min/max/mean per series) is exposed to screen readers.

**Overlay tints** (a new token group, used **only** for overlaid sessions; contrast ≥ 4.5:1 against `surfaceRaised`):

| Token      | Light     | Dark      | Contrast light / dark (on `surfaceRaised`) |
| ---------- | --------- | --------- | ------------------------------------------ |
| `overlay1` | `#B26200` | `#FFB74D` | 4.5 / 9.6                                  |
| `overlay2` | `#00796B` | `#4DB6AC` | 5.3 / 6.8                                  |
| `overlay3` | `#8E24AA` | `#CE93D8` | 7.0 / 7.0                                  |
| `overlay4` | `#6D6D00` | `#DCE775` | 5.5 / 12.5                                 |

They are chosen to stay clearly away from the `stickRed` / `stickBlue` hues, so an overlay colour is not mistaken for an end.

#### 15.7.6 Settings (`/settings`)

Grouped sections, each with its own URL, and a **search field** that matches setting names, descriptions and synonyms in the current language:

| Section  | Settings                                                                                                                                                                                                                                           |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Training | Default accuracy (margin %), cue volume, cue pitch, minimum cue interval, drill presets link                                                                                                                                                       |
| Stick    | Auto-reconnect, remembered stick (forget), click / long-press thresholds, idle and recording sleep timeouts, battery warning level, **magnetometer assist (auto / off)**, **magnetic disturbance sensitivity**, **auto session-zero** (default on) |
| Audio    | Clip volume, **test each clip and the beep**                                                                                                                                                                                                       |
| Display  | Theme (system/light/dark), keep screen awake in Live, reduce motion (system/on/off), 3D detail level                                                                                                                                               |
| Units    | Angles (° / rad), acceleration (m/s² / g), angular rate (°/s / rad/s), magnetic field (µT / gauss)                                                                                                                                                 |
| Charts   | Default tips mode (Combined by default; Separate / Both also available), default frame for combined values (body / room)                                                                                                                           |
| Language | App and clip language (system / en / fi / ja)                                                                                                                                                                                                      |
| Data     | Default export format (ZIP by default / CSV), storage usage, persistent storage (web), reset settings, clear UI state, delete all data                                                                                                             |

Inline shortcuts reuse the same `SettingTile`: for example, Live's accuracy chip opens the accuracy setting in a sheet.

#### 15.7.7 About, Help and first run

- **About (`/about`):** app version and build, Rust core version, protocol version, last-seen firmware, data location ("stored only on this device / in this browser"), source link, licences (`showLicensePage`), credits.
- **Help (`/help`):** glossary (shomen, floor-zero, session-zero, heading hold, magnetic calibration, magnetic disturbance, red/blue end, IMU and other acronyms surfaced in the app), the frame diagram from §2.1, stick-button guide (click vs long press), what the trail means, accuracy explained.
- **First run (`/welcome`):** what Shirotaru does → why each permission is needed (shown **before** the OS prompt) → connect the stick → floor-zero → done. It can be skipped and resumed. On web the flow is: what the viewer does → import.

### 15.8 Accessibility

Target: **WCAG 2.2 level AA**, plus the AAA target size (2.5.5) for all controls.

- **Hit areas:** at least **48 × 48 dp** with 8 dp spacing for every interactive element; **≥ 72 dp** for session controls (record, stop, confirm zero) and for anything used during practice. Small visual icons get padded hit areas.
- **Contrast:** text ≥ 4.5:1; large text, UI component boundaries, focus indicators and chart lines ≥ 3:1. Measured contrast of the §4 tokens:

  | Token on `surface` / `surfaceRaised` | Light       | Dark        | Use                                                        |
  | ------------------------------------ | ----------- | ----------- | ---------------------------------------------------------- |
  | `onSurface`                          | 16.3 / 17.4 | 16.0 / 14.2 | ✓ text                                                     |
  | `onSurfaceMuted`                     | 5.0 / 5.3   | 7.2 / 6.4   | ✓ text, input outlines, focus ring                         |
  | `stickRed`                           | 5.3 / 5.6   | 5.4 / 4.8   | ✓ text and lines                                           |
  | `stickBlue`                          | 5.4 / 5.8   | 7.1 / 6.3   | ✓ text and lines                                           |
  | `divider`                            | 1.2 / 1.3   | 1.3 / 1.2   | **decoration only**, never a boundary that carries meaning |

- **Red and blue are only 1.0–1.3:1 apart in luminance**, so in greyscale and for some colour-vision deficiencies they look the same. **End identity is therefore always doubled** with the `EndBadge` letter and marker shape. The same applies to status: on-target, warnings and errors always have an icon and text.
- **Screen readers:** every control has a semantics label (tooltips double as labels); state changes (connected, recording started/stopped, drift suspected, zero done) are announced as live regions; the 3D view exposes the current pose as text (elevation, azimuth, roll); charts offer the data table and summary (§15.7.5).
- **No drag-only operations (WCAG 2.5.7):** range selector, timing knots, pane splits and the scrubber all have buttons or numeric fields as alternatives.
- **Keyboard (web/desktop):** full operability with a visible focus ring; shortcuts: Space play/pause, ←/→ step frame, Shift+←/→ step 1 s, +/− zoom, `R` reset camera, `/` search, `?` shortcut help.
- **Text scaling** to 200 % ([§15.5](#155-responsive-layout)); **reduce motion** follows the OS (`MediaQuery.disableAnimations`) with an override. Nothing animates or autoplays without the user's action.
- **Audio and visual parity:** every audio clip has a matching banner or notification. The phone-link stall, 10 s blue-end data stall, low battery, stick sleep and call-back have clips; when the phone link is stalled it takes priority over the blue-end warning. Drift, magnetic disturbance and degraded sync without a data stall are visual only.
- **Tests:** widget tests use `meetsGuideline(androidTapTargetGuideline)`, `iOSTapTargetGuideline`, `labeledTapTargetGuideline` and `textContrastGuideline` on every screen; a manual TalkBack and VoiceOver pass and a keyboard-only web pass are on the release checklist.

### 15.9 Usability

- **Consistent placement:** the primary action of a screen is in the same place every time (bottom on compact, top-right on expanded+); destructive actions are in the overflow menu.
- **Undo over confirm:** delete, reset and remove-from-overlay show an `UndoSnackBar`. Only irreversible bulk actions (delete all data) and stopping a recording from the UI ask for confirmation.
- **Contextual shortcuts:** a value that can be changed shows where to change it (Live accuracy chip → accuracy setting, drift banner → zero reset, battery chip → stick panel).
- **No haptics, anywhere (D34).** No `HapticFeedback` or vibration calls, no vibration permission, and notification channels with vibration off. Shared components disable press feedback ([§15.6](#156-reusable-components)); a widget test and a CI grep guard it ([§9](#-9-testing-strategy), [§10](#-10-github-actions-minimal-ci-minutes)). iOS system notification haptics are controlled by the OS and are not requested by the app.
- **Plain language** with glossary tooltips on dojo terms; numbers always show units.
- **First-use hints** appear once per feature, can be dismissed, and are remembered.
- **Empty, loading and error states** always say what to do next. Errors that the user can fix (permission denied, Bluetooth off, stick asleep, wrong firmware) link straight to the fix.
- **Findability check:** before each release, run these tasks on a phone and on a 1920 px browser. Each must be doable without help in ≤ 2 taps from the destination:
  1. Start a thrust drill at 70 % accuracy.
  2. Re-zero during a recording.
  3. Find last week's sessions that follow a given recording.
  4. Make the first half of a recording 20 % slower for the next attempt.
  5. Overlay two attempts and plot blue-end angular rate magnitude.
  6. Save that chart as a preset and open it via its link after a restart.
  7. Change the cue volume.
  8. Find the app and firmware versions.

### 15.10 Localisation and formatting

- English, Finnish and Japanese UI ([§8](#-8-audio-clip-catalogue)). Layouts assume **Finnish strings can be ~40 % longer** than English; no fixed-width labels.
- A Japanese font (Noto Sans JP) is bundled alongside the Latin font, so goldens and web render the same glyphs.
- Dates, times, numbers and durations go through `intl` in the app language; units follow the Units setting.
- The `EndBadge` letters are localised (R/B, P/S, 赤/青). Internal series keys and URLs are not.

### 15.11 Data additions required by the UI

These extend [§7](#-7-data-layer-and-export):

| Entity / field                                                                      | Purpose                                                                                                                                                                     |
| ----------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `session.id` (UUID v4)                                                              | URL identity; also written to `…_meta.json`, so a re-imported session keeps its ID and URL. Import with an existing ID opens the existing session instead of duplicating it |
| `session.name`, `session.notes`                                                     | Shown and searched in the list                                                                                                                                              |
| `session.follows_id`, `session.timing_snapshot`, `session.scoring_snapshot`         | Lineage and the frozen warp, scoring options and beats the attempt followed                                                                                                 |
| `movement_presets(id, reference_session_id, name, json, schema_v)`                  | Named local preset with selected aspects, reference beats and timing                                                                                                        |
| `session.interrupted`, `session.imported_at`                                        | Flags in the list                                                                                                                                                           |
| `stick_calibrations(stick_id, gyro_offset_json, mag_cal_json, quality, updated_at)` | Per-stick gyro offsets and per-end magnetic calibration; the session keeps the snapshot it used (`calibration_json`)                                                        |
| `session.owner_id` (nullable, always null now)                                      | Reserved for profiles/cloud; no UI                                                                                                                                          |
| `timing_draft(session_id, json)`                                                    | The next-session timing being edited                                                                                                                                        |
| `chart_preset(id, name, json, v)`                                                   | Saved chart configurations (series keys, X, alignment, tips mode, frame)                                                                                                    |
| `drill_preset(id, name, target, margin_pct)`                                        | Thrust drill presets (C2 starters seeded on first run)                                                                                                                      |
| `view_state(entity_id, json, v)`                                                    | Per-session and per-workspace view state                                                                                                                                    |

### 15.12 Flutter software architecture (`app/`)

- **State management & DI (`flutter_riverpod`):** Riverpod (`Notifier`, `AsyncNotifier`, `StreamProvider`) is the single state-management and dependency-injection layer across the app. All external boundaries (`RustBridge`, `BleTransport`, `FileStore`, `SessionRepository`, `AudioEngine`, `NotificationService`, `BackgroundRunner`, `PreferencesStore`) are exposed as providers and overridden in `ProviderScope` with `mocktail` fakes during unit and widget tests. High-frequency 20 Hz pose updates and chart viewport buffers stay inside `ValueNotifier`s owned by their controllers so `Stick3DView` and `ChartPanel` repaint without rebuilding the widget tree.
- **Feature-first module structure (`app/lib/`):**

  ```
  app/lib/
  ├── main.dart               # ProviderScope bootstrap, RustLib.init(), platform init
  ├── core/
  │   ├── bridge/             # RustBridge Dart interface + flutter_rust_bridge adapter
  │   ├── ble/                # BleTransport interface + conditional mobile/web impls
  │   ├── background/         # BackgroundRunner + NotificationService (conditional imports)
  │   ├── audio/              # AudioEngine (flutter_soloud synth + clips + audio focus)
  │   ├── storage/            # drift DB, FileStore (mobile/web), PreferencesStore, SessionRepository
  │   ├── logging/            # In-app 500-entry ring-buffer logger + sealed AppError hierarchy
  │   ├── router/             # go_router config, query-param codecs, last-route restore
  │   ├── theme/              # §4 tokens, overlay tints, Breakpoints
  │   └── l10n/               # gen-l10n ARB files (app_en.arb, app_fi.arb, app_ja.arb)
  ├── widgets/                # §15.6 shared reusable components (one file per component)
  └── features/               # live/, sessions/, charts/, stick/, drills/, settings/, onboarding/
                              #   each split into controllers/ (Riverpod), screens/, widgets/
  ```

  Dependency rule: `features/*` may import `core/*` and `widgets/*`, never another feature's private widgets; `core/*` never imports UI widgets.

- **Recording & background lifecycle ownership:**
  - `ConnectionController` and `RecordingController` are **`keepAlive` app-scoped Riverpod providers**, never owned by `LiveScreen`. Navigating away from Live pauses only the 20 Hz 3D painter; BLE streaming, cumulative ACKs, `.sbo` appending, and audio cues continue uninterrupted.
  - **Android foreground service (`flutter_foreground_task`):** acts purely as a process-retention anchor (`connectedDevice` + `mediaPlayback`) while BLE, Rust FFI (`LiveSessionHandle`), file writes, and `flutter_soloud` remain in the **main Flutter isolate**, avoiding cross-isolate packet copying and duplicate Rust/audio engines.
  - **Audio session focus:** configure iOS `AVAudioSessionCategoryPlayback` with `duckOthers` and Android `AudioAttributes` (`USAGE_ASSISTANCE_NAVIGATION_GUIDANCE`, transient ducking) so cues and warnings play reliably with the screen off without permanently stopping other audio.
- **Observability & error handling:**
  - `core/*` services write structured entries (`timestamp`, `level`, `subsystem`, `message`, `error`) to an in-memory 500-entry ring buffer (`DiagnosticsLog`), powering "Copy diagnostics" in `/stick/diagnostics` ([§15.7.4](#1574-stick-stick-and-zero-reset)).
  - A sealed `AppError` hierarchy (`BleError`, `ProtocolVersionMismatch`, `BridgeError`, `StorageError`, `ImportError`) maps every failure to a localised, actionable `ErrorState` or `AppBanner`.
- **Static analysis & l10n completeness:**
  - `analysis_options.yaml` extends `flutter_lints` with `strict-casts: true`, `strict-inference: true`, `strict-raw-types: true`, and `unawaited_futures`.
  - `l10n.yaml` outputs `untranslated-messages-file`; the PR `flutter` CI job fails if any message key is missing in `en`, `fi`, or `ja`.

## 🔗 16. References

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
