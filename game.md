# Shirotaru: first-person bō game implementation plan

## 1. Product and release scope

Build an offline, single-player 3D rhythm game. The phone receives input from the Shirotaru stick over Bluetooth Low Energy (BLE) and can show the game on a large, wired monitor. The player faces a stylized opponent carrying a virtual 182 cm bō. Gentle controller tilts select on-screen symbols, and a correct selection clears a round. Each victory can be watched afterward from the side.

The first level has ten encounters, inspired by the ten-part structure of Ryukyu Kobudo's Bō 10 Kumite. They are **fictional motion puzzles, not a reconstruction of the actual attack or response sequence, and not a training or assessment tool**. The round numbers are game progression, not a mapping to technique numbers. Credit the tradition and have a practitioner review the attribution, terminology and presentation. Do not label the fictional belt order or game results as real ranks or proficiency.

### 1.1 Fun hypothesis and success definition

The plan's technical rigor must be matched by an explicit theory of why the game is enjoyable. **Hypothesis:** the core pleasure is a brief *flow state* — the player makes a small, deliberate tilt, the world responds instantly and legibly, and a short confirmation hold produces a clean "click" of resolution. The ten rounds exist to vary that sensation, not to test skill.

Success for v1 is therefore defined on three axes:

| Axis | v1 success criterion |
| --- | --- |
| **Core feel** | In a playtest with five people new to the genre, every participant completes `r01` unaided, and at least four of five voluntarily replay at least one round to improve their execution. |
| **Technical** | All verification-matrix gates in §9 pass on qualified hardware. |
| **Accessibility** | A WCAG 2.2 AA / EN 301 549 audit at Milestone 4 finds no release-blocking issues on either platform. |

If the core-feel criterion fails at Milestone 1, the team stops content production and iterates on the confirmation action, visual feedback and audio before adding rounds. A technically correct game that is not satisfying to play is a failed product, not a deferred one.

| v1 ships | Out of scope |
| --- | --- |
| Landscape Android and iOS app; phone-only and qualified wired mirroring setups | Browser BLE play, wireless casting, and a separate spectator feed |
| One monochrome arena, one generic low-poly character rig, ten opponent cues baked from build-time CSVs | Actual paired techniques, contact, body or weapon hit detection, force or speed scoring |
| POV front hand and 60 cm of virtual bō; full avatar in optional side replays | Head, hand, foot or room position tracking; multiplayer and likeness customization |
| BLE setup, an equivalent seated/touch mode, local progress and replay library | Firmware changes, new hardware, accounts, sharing, cloud or analytics |
| On-device, opt-in session logging that never leaves the device without explicit export | Any network sync, crash reporting, or remote analytics |

Motion play is solo and non-contact. Prompt for a clear area before arming BLE play: no nearby people, pets or obstructions, and keep the phone, monitor, and cable outside the controller's reach. Keep the interface operable with small, comfortable movements; never require swinging, stepping, reaching, or pointing at the screen. Offer seated touch play before pairing or permission prompts. The app cannot detect physical clearance or make a room safe. No vibration or haptics, following [the sensor specification](./plan.md#-11-decisions-log).

## 2. Level 1: the ten-round game loop

1. **Home → Setup.** Choose stick or touch. For stick input, check permissions, connect, check tracking, capture a still neutral reference, and offer a no-score preview. Choose phone-only or check that the wired monitor mirrors the full image and audio is routed as expected.
2. **Ready → Countdown → Play.** The opponent makes an abstract cue animation while the HUD displays a matching shape and word. Move the selector with a small tilt, or tap the equivalent touch control. Confirm by holding the selection briefly in stick mode; touch uses a deliberate tap rather than requiring a sustained press. Both sources use the same available symbols and puzzle rules. There is no simulated contact.
3. **Clear → Result.** Advance to the next round, retry this round, or choose **Watch from side**. An incorrect selection prompts another try, not a hit or punishment. **Pause** stays available; a tracking failure is a pause, not a miss.
4. **Finish.** Show `10/10` cleared and links to the ten victory replays. Save clears after each win. Later sessions may select any previously unlocked round; replay never advances progress.

Use readable, labeled symbols in three selector states: `Circle`, `Bar`, `Diamond`. The middle state is neutral. Sections with more than one symbol advance one at a time, showing which symbol was accepted. Accept at most one selection per confirmation; require the previous selection to release before advancing. An explicit on-screen gesture-free **Retry** is available. There is no score bonus for fast movement or finishing early. The countdown announces when input starts without asking for precision timing; the cue stays until completion or pause.

### 2.1 Onboarding, practice and difficulty

The jump from a single action (`r01`) to a two-symbol sequence (`r04`) and then to a choose-from-two puzzle (`r07`) is a steep competence curve. The game must let players feel capable quickly.

- **Practice mode.** Every distinct mechanic (`single`, `sequence`, `choice`) gets a labeled, unscored practice variant reachable from the round-select screen. Practice never advances progress and never writes a replay. It is available in both input modes and shares the same state machine.
- **Dynamic assist.** A per-profile assist level adjusts two non-skill parameters within published bounds: the confirmation hold duration (shorter hold at higher assist) and the visual scale of HUD cues. Assist adapts from recent per-round retry count and resets when the player clears a round cleanly. It never changes the symbol sequences, the puzzle rules, or the latency gate, and the current assist level is always visible in the HUD settings.
- **Neutral re-entry.** Any return from pause, tracking loss or interruption restarts the current round at `Ready` and shows the neutral selector before countdown, so the player is never asked to resume mid-gesture.

### 2.2 The Finish screen as a reward

The finish screen is the emotional climax, not a progress report. It must:

- Present `10/10` prominently, then autoplay a **highlight reel**: three to five short, stylized excerpts drawn from the player's saved victory replays, cut on cue events and rendered from the fixed lateral camera.
- Offer the replay library, a *Watch all* option, and a single obvious *Play again* that returns to round select with progress intact.
- Avoid scores, timers or rankings. The reel is a memory of what the player did, presented with the game's own visual language.

The reel is composed at finish time from local replay data only; it does not auto-upload and requires no connection.

| Round ID | Working title | Game mechanic | Opponent presentation |
| --- | --- | --- | --- |
| `r01` | First Light | Select `Bar`; tutorial labels both inputs | Arena wakes; small glow on the silhouette |
| `r02` | Orbit | Select `Circle` | Floating ring animates beside the silhouette |
| `r03` | Facet | Select `Diamond` | Geometric accent unfolds |
| `r04` | Two Notes | `Bar`, then `Circle` | Two separated animation accents |
| `r05` | Echo | `Diamond`, then `Bar` | Second accent echoes visually |
| `r06` | Return | `Circle`, then `Bar` | Cue returns to its neutral loop |
| `r07` | Lantern | Choose the labeled symbol from two displayed choices | Two static ornaments frame the opponent |
| `r08` | Pattern | `Diamond`, `Bar`, `Circle`, with the list visible | Three stepped light changes |
| `r09` | Encore | `Circle`, `Bar`, `Diamond`, with a progress marker | Short, abstract looping silhouette animation |
| `r10` | Finale | `Bar`, `Circle`, `Bar`, `Diamond`, with the same generous input rules | Distinct closing animation, then a still victory pose |

All rounds use the same finite state machine: `Ready → Countdown → Active → Won → Results`. `Countdown` and `Active` can enter `Paused(reason)`; resuming requires confirmation and restarts the current round at `Ready` without clearing any previous wins. **Watch from side** opens `Replay` as a separate viewer. Platform interruption, cable removal during external-display play (when observable), and loss of fresh tracking all close the input gate. No round, animation cue, or audio countdown resumes automatically.

## 3. Stack comparison and decision

| Variant | Architecture | Pros | Cons and acceptance conditions |
| --- | --- | --- | --- |
| **A. Flutter + [Flutter Scene](https://fscene.dev/getting-started/) + Rust (recommended)** | Flutter owns BLE, permissions, HUD and menus; Dart owns game rules and the replay timeline. Flutter Scene renders the 3D view. Rust owns protocol, fusion and build-time CSV conversion, with [`flutter_rust_bridge`](https://pub.dev/packages/flutter_rust_bridge) for live sensor calls. | One Flutter app and lifecycle. Supports skinned glTF and [direct animation seeking](https://fscene.dev/guides/animation/) for replay scrubbing. Reuses the recorder's planned Flutter BLE layer. | Requires [Flutter 3.47+ and Flutter GPU/Impeller](https://fscene.dev/getting-started/installation/). Pre-1.0; must be isolated behind an abstraction layer and canary-tested (see §3.1). Verify signed builds and frame pacing with real BLE and wired mirroring on both OSes. |
| **B. Flutter + [Thermion](https://pub.dev/packages/thermion_flutter) + Rust** | Keep the same Dart gameplay and Rust sensor boundaries; use Thermion's Flutter plugin to render glTF and skeletal animation through its bundled Filament dependency. | Retains the Flutter UI and BLE layer without depending on Flutter GPU for the 3D renderer. Reuse the same GLB assets and round pack as A. Falls out of the same renderer abstraction as A. | A rendering toolkit rather than a game engine. Dart must coordinate the scene clock and replay. Verify exact animation seeking, native packaging and render-surface recovery on both OSes. |
| **C. [Native Bevy](https://github.com/bevyengine/bevy/tree/latest/examples/mobile) + Rust + [`btleplug`](https://docs.rs/crate/btleplug/latest)** | Bevy owns 3D, game rules, replay and menus. The game calls the sensor crates directly and uses `btleplug` as a candidate mobile BLE client. Flutter remains the separate recorder app. | One Rust game runtime with no Flutter rendering bridge. Bevy supports [skinned glTF animation](https://bevy.org/examples/animation/animated-mesh/) and provides Android and iOS examples. | Less reuse of the planned Flutter UI and BLE layer. Verify mobile permissions, bonding, callback and lifecycle behavior, accessibility and wired mirroring in signed builds. |

**Decision:** Prototype A first. Author application and gameplay code in Dart and Rust; platform tooling and native code inside dependencies do not change that boundary. The sensor app's `CustomPainter` stick preview is not the game renderer. If Flutter GPU fails an acceptance test, try B with the same assets, devices and tests. Evaluate C if the Flutter approaches cannot meet the gates. Compile Rust natively for Android and iOS; WASM is not part of the mobile BLE path. A desktop render or browser demo does not qualify BLE and wired output.

### 3.1 Renderer de-risking

Flutter Scene is pre-1.0 and may make breaking changes. Two mechanisms contain that risk:

- **Renderer abstraction layer.** All scene setup, camera control, skinned-actor loading, animation seeking and frame submission go through a narrow Dart interface (`GameRenderer`). Game rules, HUD and replay timing never call `flutter_scene` APIs directly. The interface is small enough that a Thermion implementation (§3 Variant B) is a bounded port, not a rewrite. The abstraction layer is part of Milestone 0 and is covered by its own tests.
- **Daily canary.** CI runs the renderer contract suite and a representative scene (one skinned actor, one seek, one frame) against the latest published `flutter_scene` and Flutter SDK every day. A break opens an issue automatically and pins the last green version in the release branch. The canary is also run on each dependency-update PR.

### 3.2 BLE client library strategy

`universal_ble` is the first choice for breadth; `flutter_reactive_ble` is the fallback when a platform proves unstable or when fine-grained connection-parameter requests are needed. Both sit behind the same adapter contract in §4, so switching is a build-time decision, not a gameplay change. For each candidate library, Milestone 0 records: negotiated ATT MTU, negotiated connection interval, peripheral latency, bonded-reconnect behavior, and callback behavior across background/foreground on qualified hardware. A library that cannot demonstrate a stable bonded reconnect and bounded sample cadence on a qualified device is rejected regardless of feature claims.

## 4. Runtime architecture

```text
Stick → Flutter BLE adapter → Rust protocol + fusion → latest pose/health
                                                               │
Touch / fixture input ─────────────────────────────────────────┴→ selector
                                                                  │
Bundled level pack → round state + scene clock ← confirmed input ──┘
                           │
                  renderer / HUD / audio → phone → wired monitor mirror
                           │
                  local progress + victory replay + opt-in session log
```

For A, keep `game/` as a separate Flutter app beside the recorder. Reuse its planned BLE adapter, with `universal_ble` first and `flutter_reactive_ble` as fallback. Put the rendering-independent `flutter_rust_bridge` adapter and host-side content compiler in the planned Rust workspace. Expose bounded operations to open/reset a session, push each frame with its monotonic arrival timestamp, produce outbound protocol actions, and read the newest pose and diagnostics. Keep dense buffers behind an opaque Rust handle and serialize frame processing. The Flutter Scene view reads an immutable latest snapshot without blocking on BLE. Let the Dart scene clock drive replay animation timestamps. Use one game-state owner, one clock and one connection even when a monitor is plugged in.

| Boundary | Minimum contract |
| --- | --- |
| Flutter BLE adapter → Rust | Raw frame bytes, connection epoch and monotonic arrival time; the adapter executes returned outbound protocol actions through the BLE plugin and surfaces transport errors |
| Rust → input source | `boot_id`, shared gateway `t_us`, host freshness metadata, body-to-room quaternion with explicit component order, per-end coverage and sync, clip/gap flags, heading health and typed errors |
| Input → round | `Select(symbol)`, `Confirm`, `Pause(reason)`, `ResumeRequested`; no double dispatch and no stale events across rounds or source switches |
| Round → scene / replay | Content version, round ID, active clock tick, cue/selection/outcome events and artist-facing display parameters |
| Round / session → session log | Append-only, per-session records: round ID, source mode, retries, assist level, pause reasons, outcome and durations; no raw sensor frames, no persistent identifiers |

### 4.1 On-device session telemetry

The game is offline, but it cannot be tuned blind. An **opt-in, on-device, local-only** session log records anonymized play data for the player's own use and for export when the player chooses:

- Records per session: rounds attempted, retries per round, which symbol was mis-selected, pause reasons, assist level changes and time-to-clear (for tuning only, never shown as a score).
- Never records raw BLE frames, health history, physical motion, audio or video, and contains no device or account identifier.
- Is displayed to the player in a plain-language *Session history* screen and can be exported as a file or deleted at any time with confirmation.
- Is never transmitted by the app. There is no network code path that sends it.

This log is the primary input to difficulty tuning and to the accessibility audit. Fixture builds additionally emit a developer-only verbose log; both are excluded from release builds except the opt-in player-facing log.

### 4.2 Degraded-state visual language

Tracking quality states need a consistent, calm visual vocabulary so players understand *why* input is gated without feeling the game is broken:

| State | Input | Visual | Audio |
| --- | --- | --- | --- |
| Fresh, healthy | Open | Neutral selector, no overlays | None |
| Degraded heading (gyro-only) | Open (tilt still valid) | Subtle desaturation of the virtual stick tip; small *heading weak* glyph in HUD | None by default |
| Stale or gapped IMU | Closed | Stick fades to a faint outline; HUD shows *Input paused — tracking* | Soft, non-alarming cue; captions on |
| Disconnected / rebooting | Closed | Explicit *Reconnect required* panel with steps | As above |
| Pause (user or system) | Closed | Standard pause overlay | None |

No state uses flashing or color alone; shape and text always duplicate meaning.

### Controller at a glance

- **Sensors:** The 182 cm bō has a 6-axis IMU (accelerometer and gyroscope) and a 3-axis magnetometer near each tip, labeled red and blue. Each IMU samples at **104 Hz**, each magnetometer at **50 Hz**. The phone fuses the readings into orientation; the stick does not report position.
- **Connection:** The phone connects to one ESP32-C3 gateway over bonded **Bluetooth Low Energy (BLE)**, whether one board reads both ends (`single`) or a second board relays blue-end data to the gateway (`paired`). No second phone connection is needed.
- **Delivery:** Expect bursts about every **100 ms**, not one notification per sample, at roughly **3.1 kB/s** of sensor data before overhead. The gateway timestamps samples in microseconds since boot. The target ATT MTU is **247 bytes**; below **185 bytes** the firmware uses smaller IMU batches. Test the negotiated MTU on both OSes.

### BLE and tracking

- Implement [the specified GATT profile](./plan.md#35-ble-gatt-profile-advertising-and-bonding): filter by the Shirotaru service UUID, use OS bonding, read `DeviceInfo`, subscribe to updates, and use the telemetry, power indication and ACK characteristics as specified. Keep iOS peripheral identifiers and Android reconnect identity platform-specific. Handle permission denied/revoked, encryption or stale bond, protocol mismatch, and follower presence as distinct states. No custom HID protocol or new firmware commands.
- Reuse `shirotaru-proto` for CRC, versioning and frame parsing, and `shirotaru-fusion` for orientation. Do not copy sensor ranges or frame definitions into the engine. Support `single` first; test late follower join and sync loss before claiming `paired` support. The IMU and magnetometer packets share a per-end counter: send cumulative ACKs from the shared contiguous sequence state roughly every 500 ms. Clear that state on a new `boot_id`; deduplicate buffered retransmissions and honor explicit gaps.
- Reuse floor-zero checks and the session-zero stillness flow from [the sensor specification](./plan.md#22-body-frame-and-calibration). Store calibration per stick in the game's private data, not by reading the Flutter app's sandbox. Magnetic calibration is optional. Use **tilt relative to neutral**, not yaw, for the selector, so degraded heading can show a warning without invalidating otherwise fresh tilt. Waking from `PowerNotice` or changing `boot_id` always requires reconnect and a new session-zero. Treat the stick button as setup confirmation only when explicitly prompted; ignore it during a round.
- Use a small dead zone, hysteresis between adjacent states and a short stable hold to confirm. Tune them for incidental changes, relaxed seated use, and the actual BLE cadence, not for proficiency. Clamp the visual response: it is an indication of the selection state, not a literal replay of the player's movements. Do not integrate acceleration for translation or infer grip changes, room position, impact or speed.
- **Do not wait for the base app's 10 s warning before pausing game input.** Start by testing a 300 ms freshness deadline for each IMU stream. Use both gateway sample progression and monotonic host time; establish the live sample-time baseline in `Ready` from regularly paced arrivals, reject catch-up bursts after a reconnect, and reset the baseline when continuity is lost. A recent BLE callback alone does not make old buffered samples fresh. Drop scoring input on stale, missing, clipped or unsynchronized two-end poses; tolerate single-magnetometer/gyro-only heading as long as tilt remains valid. Clear any pending hold on a pause, wait for a fresh valid window, and require **Resume** to re-arm. Use the specified link/follower diagnostic messages for longer stalls.
- BLE gameplay is foreground only. On lock, background, or a call, stop accepting input, checkpoint any committed win, and release the wake lock on exit. On return, recheck permissions, link and neutral reference before allowing a restart. Touch and fixture sources exercise the same state machine without BLE; use fixture input only in dev/test builds.

## 5. Build-time opponent recordings

The Shirotaru sensor provides orientation, not body poses or the staff's position. Use **solo, non-contact recordings of small, theatrical gestures** to give the opponent's animation personality. Do not use real attack/counter recordings, or match the original timings, directions and trajectories of a technique set. The CSV drives a stylized accent layer; the animator owns the walk-in, character root, hands, staff attachment and idle/victory poses. The body and staff form one generic rig; no video, photogrammetry or performer likeness is required.

1. **Capture/export.** Record one approved cue source for each `r01`–`r10` in the sensor app. Export [sensor CSV v2 and its matching metadata](./plan.md#-7-data-layer-and-export), or unpack the recorder's ZIP as a build input. This CSV contains time in gateway microseconds since session-zero, tagged IMU and magnetometer rows with calibrated SI columns, and separate event rows; it does not contain quaternions. Use synthetic fixtures while waiting for hardware. Keep raw takes and identifying metadata in a restricted production workspace, not in shipping assets.
2. **Ingest/validate.** A pinned host Rust CLI uses the shared CSV importer and fusion crate. Require a recognized header and matching metadata for production, strictly increasing timestamps per sensor/end stream within the cue, finite values, a valid calibration snapshot and usable coverage at both ends. Reject ambiguous trims, gaps, clips, or re-zero events inside a selected interval, and report round/source plus the line number where applicable. Normal interleaving of IMU, magnetometer and event rows is not a timestamp error. Do not fall back to the recorder's approximate metadata-free replay for production.
3. **Bake.** Use a reviewed manifest per round with source hash, trim interval, rights/review status, animation ID, palette token, text keys and abstract puzzle ID. Collapse the orientation envelope to a coarse, unitless `expression` channel for the rig or adjacent ornament; author cue timings and the character animation independently on the game timeline. The compiled curve must not encode absolute position, limb paths, direction sequences, or original sample timings. Review the rendered result for style and non-contact presentation. Keep export provenance in a build report, not in the app.
4. **Package.** Sort entries by explicit level order and generate one versioned runtime pack: `schema_version`, `content_id`, ordered `rounds[{id, clip_id, style_id, puzzle_id, duration_ticks, cue_events, expression_keys}]`. `expression_keys` contain `(tick, value)` with a finite normalized value and monotonically increasing tick. Quantize at a fixed published rate (start with 60 ticks/s), hash the serialized output, and verify identical inputs produce the same bytes. Bake the pack before Android/iOS export. Ship no raw CSVs, sensor metadata, source paths or names. There is no CSV import UI in the game.
5. **Validate in CI.** Fail the release build if one of the ten IDs is missing or duplicated, any referenced asset/text key fails to resolve, an event/key is out of range, an entry is unreviewed, or the schema/hash verification fails. Check the packaged asset inventory for raw recordings. Keep valid, invalid and synthetic golden fixtures small enough for ordinary CI.

### 5.1 Content-review redundancy and synthetic library

A single reviewer is a single point of failure and a schedule risk. Two mitigations are mandatory:

- **Two named reviewers** (primary and backup) for cultural attribution, terminology and non-contact presentation, each approving against a written checklist. The release build records which reviewer approved each round.
- **A standing synthetic clip library** of valid, non-identifying CSV fixtures covering every mechanic, so engineering, UI and replay work are never blocked on approved takes. Synthetic clips are clearly tagged, are never shipped, and are excluded from the reviewer queue.

## 6. Cameras, geometry and art

**POV.** Fixed eye-height camera, facing the opponent, stable horizon, no head bob, camera shake, or stick-driven camera rotation. In this view the defender contributes only the front hand and the adjacent **60 cm from that hand to the visible tip**. Render a separate foreground mesh anchored at the front-hand grip, with the stick moving with the hand. Do not use the near plane as a cropping tool. Exclude the rear stick, rear hand, player body, and their shadows/reflections from the POV layer. Keep the hand and tip in frame throughout the supported selector states by adjusting the authored pose bounds and camera framing, not by asking the player to move differently.

**Scale and frame.** Use meters: virtual stick length `1.82 m`, diameter `0.03 m`. Along the asset's local long axis measured from the front tip, grip centers are `0.60 m` and `1.20 m`; `0.62 m` remains from the rear grip center to the rear tip. Verify the offsets in the asset importer. The full staff renders for both avatars in side replay; the POV foreground staff ends at the front grip plane. The input frame is +X forward (blue to red), +Y left and +Z up. Define the game world as +X right, +Y up, with the POV camera facing −Z. The room-to-world basis map is `(x, y, z) → (−y, z, −x)`. Apply it once in the scene adapter when depicting a room pose; test all three axes and establish a separate, explicit mesh-local grip axis instead of applying sensor remapping to art.

**Art direction.** Greyscale floor, background, lighting, props and interface. Only the opponent and the foreground defender elements may use character/stick color tokens. Start with one shared low-poly mesh, skeleton, outfit and animations; opponents differ **only by belt tint**, not faces, proportions, names, or voice. The player's belt is always white, visible in full-body replay only. Use a generic, replaceable defender avatar. Keep palette choices in materials and theme resources so they can be changed without touching gameplay. Shape and text duplicate every color-coded meaning; use restrained, non-flashing cues, simple silhouettes and fixed lighting.

**Rendering budget.** One world view at a time, one baked or cheap light, primitive floor geometry, two low-poly skinned actors maximum, one atlas/material family with a belt override, no realtime GI or expensive post effects. HUD sits in display-safe margins. Start with landscape framing tested at 16:9, 20:9 and 4:3; letterbox as needed to prevent the hand, tip, or cues from going offscreen. Resolution scaling may lower the 3D render resolution but not the UI text resolution.

## 7. Victory replays and local data

- Save one latest victory per round per content version. At the `Won` transition, atomically persist the clear and its replay together using an app-private, versioned store. Save stable round ID, content and rig revisions, source mode, duration/seed, clocked visual cue events, and the bounded **display animation parameters** used during the successful attempt. Do not store raw BLE frames, health history, the original physical motion, audio, or video. Set a size cap and provide **Clear progress and replays** with confirmation.
- Replay reconstructs the game scene, not the physical player's movements. Use the same content and outcome timeline and a fixed lateral camera showing both full avatars and their virtual staffs; pose the white-belt defender with authored animation driven by the recorded display parameters. Label the view **Stylized replay**. Offer play/pause, restart and scrub with step buttons. It works offline without a connected controller, never autoplays, and never modifies a clear or uses live input.
- Seek by active ticks: resolve events up to the target tick and sample animations at that tick rather than simulating intermediate rendered frames. Paused wall-clock time is not part of the track. Verify the last frame and event order across direct seek and linear playback. After an update, keep progress by stable ID. If old content/rig revisions cannot be loaded, explain that the replay is unavailable rather than rendering it against mismatched assets.
- Store display, reduced-motion, sound and input preferences separately from progress; never resume a live round after process death. Make save errors explicit, let the user retry, and do not claim a replay was saved if persistence failed. Localize UI and matching captions for the base project's English, Finnish and Japanese release languages.
- The opt-in session log (§4.1) is stored in the same private store, is excluded from replay and highlight-reel data, and is deletable independently.

## 8. Wired display and mobile UX

**v1 uses OS wired mirroring**, so phone touch controls remain available and one render drives both screens. Qualify specific Android 13+ and iOS 26+ phone/adapter/monitor combinations that support wired video; a USB-C connector alone does not guarantee display output. Check orientation, aspect ratio, overscan, audio routing, hot-plug behavior and simultaneous BLE on actual hardware. Use an ordinary wired video adapter or dock for supported phones; document compatibility rather than promising every Android phone will drive a monitor. Keep the phone usable in all cases. Display setup can be confirmed by the user where the OS does not expose mirror status; do not assume hot-plug callbacks always exist.

Start with 1080p60 output where supported. Qualify 1080p on the monitor while allowing the engine to render the world at a lower internal scale; offer game/low-latency monitor mode in setup help. Pause on detectable output loss; if it is not detectable, the phone remains the control surface and **Pause** is always available. On a detectable change, remap the layout and require affirmative resume. Do not silently switch to wireless or alter system display settings.

If a later release needs a clean independent game feed on the monitor and menus only on the phone, test [Android `Presentation`](https://developer.android.com/reference/android/app/Presentation) and [iOS connected-display scenes](https://developer.apple.com/documentation/uikit/presenting-content-on-a-connected-display) against the chosen engine. Those APIs do not themselves guarantee that an engine can render to a second surface. Do not build that integration for v1.

Keep the HUD limited to round number, cue/selection, progress and pause. Use large labels readable from the intended viewing distance, safe margins, high contrast, optional spoken cues with equivalent captions, reduced motion and a no-sound mode. Provide 48 dp-equivalent minimum hit targets, larger play/pause controls, scalable text, and non-drag alternatives to the replay scrubber. Put interactive controls and status in accessible Flutter widgets outside the 3D view.

### 8.1 Accessibility as a release gate

Accessibility is verified, not assumed:

- **Semantics for 3D-adjacent HUD.** Every cue, selection state, progress marker and degraded-tracking notice exposes a `Semantics` label and live-region update through Flutter widgets layered over the render view. The 3D view itself is not the accessibility surface.
- **Formal audit.** Milestone 4 includes a WCAG 2.2 AA / EN 301 549 audit covering touch targets, focus order, text scaling, caption parity, reduced motion, contrast and screen-reader traversal, run on installed release builds on both platforms.
- **Release-blocking findings.** Any blocker found in the audit is fixed before store submission; a signed waiver is required for any remaining issue and is recorded in the release notes.

## 9. Milestones and acceptance gates

| Milestone | Work and exit gate |
| --- | --- |
| **0. Device and stack spike** | Install a signed Flutter Scene prototype on each mobile OS. Render a skinned model and seek a paused clip behind the `GameRenderer` interface (§3.1), with the daily canary running. Prove BLE handshake, bonded reconnect, ACKs and Rust pose access while the phone drives a wired monitor; log negotiated MTU and connection interval per device pair (§3.2). Prove cable-replug and background/foreground paths on real devices, not just simulators. Record device and adapter models, BLE packet cadence, thermal behavior and latency. Use the same tests for a fallback. Once the stack passes, pin the SDK, renderer package, Rust and platform toolchains. |
| **1. One playable round + fun validation** | Implement the foreground state machine, fake/native input and local setup. Show only the front hand and 60 cm in POV. Complete `r01` using both BLE and touch; unplug BLE during a pending confirm and prove no win occurs until a fresh, explicitly restarted round. **Fun gate:** run the §1.1 core-feel playtest with five new players; if the core-feel criterion fails, iterate on the confirmation action, visual feedback and audio before starting content production. |
| **2. Recorded content and replay** | Bake one real non-contact CSV into a runtime clip, review the result, and complete one full side replay with a white-belt defender. Verify saved progress/replay after relaunch and matching visual timeline when scrubbing. Verify the opt-in session log and its export/delete path. |
| **3. Ten rounds and release art** | Build the reviewed ten-clip pack, all cue mechanics, practice variants, assist behavior, shared rig/belt materials, setup, results and highlight-reel screens, captions and settings. Clear all ten in both modes and open each replay. No raw recording files in a signed bundle. Both named reviewers have approved every round. |
| **4. Device qualification, accessibility audit and release** | Run the matrix below, fix blockers, and ship internal Android and TestFlight builds first. Complete the WCAG 2.2 AA / EN 301 549 audit (§8.1) on installed builds and resolve all blockers. Publish the qualified wired setups and known limits. Include asset credits, licenses and store permission disclosures; verify the installed build still runs offline. |

### Verification matrix

| Area | Release acceptance |
| --- | --- |
| Protocol and recovery | Integration fixtures cover wrong protocol major, bad CRC, shared ACK sequence, duplicate/retransmitted samples, stale bursts, one missing IMU, degraded sync, gyro-only heading, sleep and reboot with a new `boot_id`. None can manufacture a selection or a win. Test permitted and denied/revoked BLE, re-bonding after stick reset, locking, interrupted audio and process restart on devices. Qualify `single` and each advertised `paired` configuration independently. |
| Device and display | At minimum: one qualified Android 13+ and one qualified iOS 26+ phone, phone-only and wired; one Android phone without wired output must remain playable locally. Repeat in practice with audio on/off and at least five cable disconnect/reconnect cycles on each qualified pair. No lost saved win, extra BLE owner or accidental resume. |
| Latency and frame pacing | Initial targets: p95 motion-to-visible-feedback ≤250 ms on the phone and ≤300 ms on the wired monitor, measured from a small controller tilt crossing the selector threshold to its first visible highlight, **excluding** the deliberate confirmation hold. Collect at least 100 transitions per claimed setup using a calibrated tilt fixture and a photodiode on the highlight area, sampled on the same clock; separately log sample age/arrival, fusion time, and frame timing to identify where delays are introduced. Target p95 render-frame time ≤16.7 ms at 60 Hz over a 20-minute test after warm-up; if needed, qualify a clearly documented stable 30 fps mode (p95 ≤33.3 ms) without relaxing input correctness or the latency gate. |
| Input and content | Identical confirmed symbol sequences yield identical outcomes regardless of input source or frame rate. Verify no progression during pause, preview, practice or replay. Deterministic builds contain exactly ten reviewed entries, and unsupported or invalid packs fail explicitly. Review each clip for fictional non-contact presentation and absence of identifiable likeness. |
| **Game feel and player outcomes** | In the Milestone 1 playtest and a Milestone 4 playtest of at least five new players each: every participant completes `r01` unaided; at least 4/5 voluntarily replay at least one round; no participant is blocked by the input gate without understanding why (exit interview). Practice mode reaches every mechanic and never advances progress. The highlight reel plays from saved replays and never requests network access. |
| Visuals and accessibility | Capture POV at neutral and extremal selector states across supported aspect ratios: front hand and the 60 cm tip segment only, neither clipped, and no defender body shadows. In every side replay check both full staffs, the white player belt, and the matching result. Verify readability on a large monitor, reduced-motion mode, audio/caption parity and screen-reader access on both mobile platforms. Complete the WCAG 2.2 AA / EN 301 549 audit with all blockers resolved. |
| Persistence and privacy | Clear and replay survive restart; failed writes are visible and retryable; outdated replay content does not reset progress; delete removes stored progress/replays as promised. The session log is opt-in, local-only, independently deletable, and provably never transmitted; release builds contain no raw recordings, no network code path for the log, and request no haptics. |

### Decisions to confirm during implementation

- **Stack and monitor hardware:** select the first Android/iOS device and adapter pairs before the engine spike; decide from measured simultaneous BLE and wired output, not feature lists. Record negotiated MTU and connection interval per pair.
- **Art:** final palette, working title, and player avatar design are deferred; reserve material tokens and a stable rig contract so those changes do not require new gameplay logic.
- **Content approval:** confirm both named reviewers before Milestone 3, with a written checklist and a signed-off approval record per round; confirm consent and distribution rights for the stylized cue derivatives before including a take.
- **Fun gate threshold:** confirm the exact core-feel pass criteria and playtest protocol before Milestone 1 so the iteration decision is not made after the fact.
- **Assist bounds:** publish the allowable range for confirmation hold duration and cue scale before Milestone 3, and confirm that assist never affects symbol sequence or latency measurements.