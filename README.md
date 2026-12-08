# shirotaru (白樽)

Shirotaru is an on-device training system for Ryukyu Kobujutsu bo practice. It
combines ESP32-C3 motion sensors with a Flutter app to record two-ended, 9-axis
(IMU plus magnetometer) stick sessions, replay motion in 2D and 3D, compare
kata, and provide audio-cued thrust-angle drills.

The firmware and phone app support both a single-board and a paired-board sensor
topology. Sessions and analysis stay on the device, with CSV export and import
available across supported platforms.

## Rust workspace

| Crate                | Role                                                                                               |
| -------------------- | -------------------------------------------------------------------------------------------------- |
| `shirotaru-proto`    | `no_std` wire protocol shared by the firmware and the app                                          |
| `shirotaru-fw-logic` | `no_std`, host-testable firmware logic                                                             |
| `shirotaru-fusion`   | calibration, two-end fusion, drift, scoring primitives, `.sbo`/CSV/ZIP formats (builds for WASM)   |
| `shirotaru-game`     | elevation selector, pace rule, round judge, round pack and the `shirotaru-pack` compiler           |
| `shirotaru_bridge`   | `flutter_rust_bridge` crate in `packages/shirotaru_bridge/rust`: live and analysed session handles |

Every dependency is pinned to an exact version and `Cargo.lock` is committed.
The quality gate is at least 96 % line coverage over the whole workspace:

```sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo llvm-cov --workspace --locked --ignore-filename-regex frb_generated --fail-under-lines 96
```

## Flutter app

A Dart pub workspace (`pubspec.yaml` at the root, one shared `pubspec.lock`):

| Path                         | Role                                                                                      |
| ---------------------------- | ----------------------------------------------------------------------------------------- |
| `app/`                       | the training app (Android, iOS, web, Windows): shell, router, storage, sessions, settings |
| `packages/shirotaru_bridge/` | `flutter_rust_bridge` plugin; generated Dart in `lib/src/rust`, Rust in `rust/`           |
| `packages/shirotaru_ui/`     | colour tokens, theme (no haptics), breakpoints and the shared widgets                     |

Set-up and checks, from the repository root:

```sh
flutter pub get
# After changing packages/shirotaru_bridge/rust/src/api/** (flutter_rust_bridge_codegen 2.13.0):
(cd packages/shirotaru_bridge && flutter_rust_bridge_codegen generate)
# After changing app/lib/core/storage/database.dart or app/lib/core/l10n:
python tool/gen_arb.py                       # the three ARB files come from one table
(cd app && flutter gen-l10n && dart run build_runner build)

(cd app && flutter analyze && flutter test)
(cd packages/shirotaru_ui && flutter test)
cargo build -p shirotaru_bridge              # then the bridge tests load the real library
(cd packages/shirotaru_bridge && flutter test)

(cd app && flutter run -d windows)           # builds the Rust core through cargokit
```

The browser build needs three generated, git-ignored assets (`drift_worker.js`,
`sqlite3.wasm`, and the Rust core as WebAssembly):

```powershell
./tool/build_web_assets.ps1
(cd app && flutter build web)
```

Slice 1 (this state) covers the Rust bridge and the app shell: routes of every
screen in the plan, persistence and last-route restore, the sessions list and
detail overview, settings, about, help and the first-run flow. Live view, BLE,
audio, the stick wizards, replay, charts, import/export and the drills and
kata screens are placeholders with working addresses.

## License

MIT License. Copyright (c) 2026 Juga Paazmaya. See [LICENSE](LICENSE).
