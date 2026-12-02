# shirotaru (白樽)

Shirotaru is an on-device training system for Ryukyu Kobujutsu bo practice. It
combines ESP32-C3 motion sensors with a Flutter app to record two-ended, 9-axis
(IMU plus magnetometer) stick sessions, replay motion in 2D and 3D, compare
kata, and provide audio-cued thrust-angle drills.

The firmware and phone app support both a single-board and a paired-board sensor
topology. Sessions and analysis stay on the device, with CSV export and import
available across supported platforms.

## License

MIT License. Copyright (c) 2026 Juga Paazmaya. See [LICENSE](LICENSE).
