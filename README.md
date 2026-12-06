# shirotaru (白樽)

Shirotaru is an on-device training system for Ryukyu Kobujutsu bo practice. It
combines ESP32-C3 motion sensors with a Flutter app to record two-ended, 9-axis
(IMU plus magnetometer) stick sessions, replay motion in 2D and 3D, compare
kata, and provide audio-cued thrust-angle drills.

The firmware and phone app support both a single-board and a paired-board sensor
topology. Sessions and analysis stay on the device, with CSV export and import
available across supported platforms.

## Rust workspace

| Crate                  | Role                                                                                                  |
| ---------------------- | ----------------------------------------------------------------------------------------------------- |
| `shirotaru-proto`      | `no_std` wire protocol shared by the firmware and the app                                             |
| `shirotaru-fw-logic`   | `no_std`, host-testable firmware logic                                                                |
| `shirotaru-fusion`     | calibration, two-end fusion, drift, scoring primitives, `.sbo`/CSV/ZIP formats (builds for WASM)      |
| `shirotaru-game`       | elevation selector, pace rule, round judge, round pack and the `shirotaru-pack` compiler              |

Every dependency is pinned to an exact version and `Cargo.lock` is committed.
The quality gate is at least 96 % line coverage over the whole workspace:

```sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo llvm-cov --workspace --locked --fail-under-lines 96
```

## License

MIT License. Copyright (c) 2026 Juga Paazmaya. See [LICENSE](LICENSE).
