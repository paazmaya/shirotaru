//! Framing with a CRC-16/IBM-3740 check.

use crc::{CRC_16_IBM_3740, Crc};

use crate::consts::{PROTO_MAJOR, PROTO_MINOR};
use crate::message::Message;

const CRC: Crc<u16> = Crc::<u16>::new(&CRC_16_IBM_3740);
const HEADER: usize = 2;
const TRAILER: usize = 2;

/// Wire version found in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    /// Major part.
    pub major: u8,
    /// Minor part.
    pub minor: u8,
}

/// Why a frame could not be encoded or decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// The output buffer is too small.
    BufferTooSmall,
    /// Shorter than header, payload and CRC.
    TooShort,
    /// The CRC does not match.
    BadCrc,
    /// The sender speaks an incompatible major version.
    MajorMismatch(u8),
    /// A message type added by a newer minor version.
    UnknownMessage,
    /// The payload is not a valid message.
    Malformed,
}

/// CRC-16/IBM-3740 of `data`.
pub fn crc16(data: &[u8]) -> u16 {
    CRC.checksum(data)
}

/// Encodes `message` into `out` and returns the frame length.
pub fn encode(message: &Message, out: &mut [u8]) -> Result<usize, FrameError> {
    if out.len() < HEADER + TRAILER {
        return Err(FrameError::BufferTooSmall);
    }
    out[0] = PROTO_MAJOR;
    out[1] = PROTO_MINOR;
    let end = out.len() - TRAILER;
    let payload_len = postcard::to_slice(message, &mut out[HEADER..end])
        .map_err(|_| FrameError::BufferTooSmall)?
        .len();
    let body = HEADER + payload_len;
    let crc = crc16(&out[..body]).to_le_bytes();
    out[body..body + TRAILER].copy_from_slice(&crc);
    Ok(body + TRAILER)
}

/// Checks and decodes one frame.
pub fn decode(frame: &[u8]) -> Result<(Version, Message), FrameError> {
    if frame.len() <= HEADER + TRAILER {
        return Err(FrameError::TooShort);
    }
    let (body, trailer) = frame.split_at(frame.len() - TRAILER);
    if crc16(body) != u16::from_le_bytes([trailer[0], trailer[1]]) {
        return Err(FrameError::BadCrc);
    }
    let version = Version {
        major: body[0],
        minor: body[1],
    };
    if version.major != PROTO_MAJOR {
        return Err(FrameError::MajorMismatch(version.major));
    }
    let payload = &body[HEADER..];
    let (variant, _) =
        postcard::take_from_bytes::<u32>(payload).map_err(|_| FrameError::Malformed)?;
    if variant >= Message::VARIANTS {
        return Err(FrameError::UnknownMessage);
    }
    // `from_bytes` ignores trailing bytes, so fields appended by a newer minor
    // version are skipped.
    let message = postcard::from_bytes(payload).map_err(|_| FrameError::Malformed)?;
    Ok((version, message))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::consts::{ESPNOW_MAX_PAYLOAD, MAX_FRAME_LEN};
    use crate::message::*;

    fn imu_packet() -> ImuPacket {
        let mut samples = ImuSamples::new();
        for _ in 0..12 {
            samples.push([i16::MIN; 6]).unwrap();
        }
        ImuPacket {
            end: End::Blue,
            stick_id: 255,
            seq: u32::MAX,
            t_us: u64::MAX >> 22,
            odr_hz_x100: u16::MAX,
            sync: SyncQuality::Degraded,
            clipping: 0x3F,
            samples,
        }
    }

    fn all_messages() -> Vec<Message> {
        let version = FirmwareVersion {
            major: 1,
            minor: 2,
            patch: 3,
        };
        let mag = MagInfo {
            part: MagPart::Qmc5883l,
            odr_hz: 50,
            range_mg: 2000,
            lsb_per_gauss: 12000,
        };
        let mut mag_samples = MagSamples::new();
        for i in 0..8 {
            mag_samples.push([i, -i, i16::MAX]).unwrap();
        }
        vec![
            Message::DeviceInfo(DeviceInfo {
                proto_major: PROTO_MAJOR,
                proto_minor: PROTO_MINOR,
                fw_version: version,
                boot_id: u32::MAX,
                topology: Topology::Paired,
                pins: FittedPins {
                    battery_sense: true,
                    follower_wake: true,
                },
                stick_id: 7,
                gateway_mac: [0xFF; 6],
                follower: Some(FollowerDetails {
                    mac: [0xEE; 6],
                    fw_version: version,
                }),
                imu_who_am_i: [0x69, 0x6A],
                mag: [mag, MagInfo::default()],
                imu_odr_hz: 104,
                accel_range_g: 16,
                gyro_range_dps: 2000,
                i2c_switch: false,
                ring_capacity_bytes: u32::MAX,
                pairing_open: true,
            }),
            Message::ImuPacket(imu_packet()),
            Message::MagPacket(MagPacket {
                end: End::Red,
                stick_id: 1,
                seq: 5,
                t_us: 123_456,
                odr_hz_x100: 5000,
                status: mag_status::OVERFLOW | mag_status::SKIPPED,
                samples: mag_samples,
            }),
            Message::ButtonEvent(ButtonEvent {
                kind: ButtonKind::PressEnd,
                t_us: 9,
                seq: 1,
            }),
            Message::Battery(Battery {
                reading: Some(BatteryReading {
                    millivolts: 3700,
                    soc_pct: 20,
                }),
                charging: None,
            }),
            Message::Diagnostics(Diagnostics {
                per_end: [EndDiagnostics {
                    imu_bus_errors: u32::MAX,
                    mag_bus_errors: u32::MAX,
                    mag_skipped: u32::MAX,
                    mag_overflow: u32::MAX,
                    fifo_overruns: u32::MAX,
                }; 2],
                dropped_packets: u32::MAX,
                ring_high_water_pct: 100,
                bad_frames: u32::MAX,
                sync: Some(SyncDiagnostics {
                    residual_us: i32::MIN,
                    missed_beacons: u32::MAX,
                }),
            }),
            Message::SyncBeacon(SyncBeacon {
                stick_id: 7,
                t_us: 1,
                counter: 2,
                sleep: true,
                imu_batch: 10,
                packet_ms: 100,
            }),
            Message::FollowerInfo(FollowerInfo {
                stick_id: 7,
                mac: [1; 6],
                fw_version: version,
                imu_who_am_i: 0x6A,
                wake_pin_fitted: true,
                mag,
            }),
            Message::Ack(Ack {
                nonce: 1,
                boot_id: 2,
                red: Some(3),
                blue: None,
            }),
            Message::Command(Command::Claim {
                client: ClientKind::Game,
                nonce: 4,
            }),
            Message::ConfigReport(ConfigReport::default()),
            Message::PowerNotice(PowerNotice {
                reason: PowerReason::NoMotion,
            }),
            Message::Gap(Gap {
                end: End::Blue,
                start_seq: 1,
                end_seq: 9,
            }),
        ]
    }

    #[test]
    fn every_message_round_trips_within_the_frame_limit() {
        let messages = all_messages();
        assert_eq!(messages.len() as u32, Message::VARIANTS);
        for (index, message) in messages.iter().enumerate() {
            let mut buf = [0u8; ESPNOW_MAX_PAYLOAD];
            let len = encode(message, &mut buf).unwrap();
            assert!(len <= MAX_FRAME_LEN, "{message:?} is {len} B");
            assert_eq!(buf[2] as usize, index, "variant index is the wire id");
            let (version, back) = decode(&buf[..len]).unwrap();
            assert_eq!(version.major, PROTO_MAJOR);
            assert_eq!(&back, message);
        }
    }

    #[test]
    fn largest_imu_payload_is_within_170_bytes() {
        let mut buf = [0u8; 250];
        let len = encode(&Message::ImuPacket(imu_packet()), &mut buf).unwrap();
        assert!(len - HEADER - TRAILER <= 170, "payload {}", len - 4);
    }

    #[test]
    fn crc_is_ccitt_false() {
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }

    #[test]
    fn encode_reports_small_buffers() {
        let message = Message::ImuPacket(imu_packet());
        assert_eq!(
            encode(&message, &mut [0; 3]),
            Err(FrameError::BufferTooSmall)
        );
        assert_eq!(
            encode(&message, &mut [0; 40]),
            Err(FrameError::BufferTooSmall)
        );
    }

    fn frame_with(version: [u8; 2], payload: &[u8]) -> Vec<u8> {
        let mut frame = version.to_vec();
        frame.extend_from_slice(payload);
        let crc = crc16(&frame);
        frame.extend_from_slice(&crc.to_le_bytes());
        frame
    }

    #[test]
    fn decode_errors() {
        assert_eq!(decode(&[1, 0, 0, 0]), Err(FrameError::TooShort));

        let mut bad = frame_with([PROTO_MAJOR, 0], &[11, 0]);
        bad[2] ^= 1;
        assert_eq!(decode(&bad), Err(FrameError::BadCrc));

        let other = frame_with([PROTO_MAJOR + 1, 0], &[11, 0]);
        assert_eq!(
            decode(&other),
            Err(FrameError::MajorMismatch(PROTO_MAJOR + 1))
        );

        let unknown = frame_with([PROTO_MAJOR, 9], &[Message::VARIANTS as u8]);
        assert_eq!(decode(&unknown), Err(FrameError::UnknownMessage));

        let truncated_id = frame_with([PROTO_MAJOR, 0], &[0x80]);
        assert_eq!(decode(&truncated_id), Err(FrameError::Malformed));

        let truncated_body = frame_with([PROTO_MAJOR, 0], &[1, 0]);
        assert_eq!(decode(&truncated_body), Err(FrameError::Malformed));
    }

    #[test]
    fn newer_minor_with_extra_fields_still_decodes() {
        let frame = frame_with([PROTO_MAJOR, PROTO_MINOR + 1], &[11, 0, 0xAA, 0xBB]);
        let (version, message) = decode(&frame).unwrap();
        assert_eq!(version.minor, PROTO_MINOR + 1);
        assert!(matches!(message, Message::PowerNotice(_)));
    }

    proptest! {
        #[test]
        fn decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..300)) {
            let _ = decode(&bytes);
        }

        #[test]
        fn decode_never_panics_with_a_valid_crc(
            payload in proptest::collection::vec(any::<u8>(), 1..200)
        ) {
            let _ = decode(&frame_with([PROTO_MAJOR, PROTO_MINOR], &payload));
        }

        #[test]
        fn single_bit_flips_are_detected(index in 0usize..170, bit in 0u8..8) {
            let mut buf = [0u8; 250];
            let len = encode(&Message::ImuPacket(imu_packet()), &mut buf).unwrap();
            buf[index % len] ^= 1 << bit;
            prop_assert_eq!(decode(&buf[..len]), Err(FrameError::BadCrc));
        }

        #[test]
        fn imu_samples_round_trip(
            samples in proptest::collection::vec(proptest::array::uniform6(any::<i16>()), 0..=12),
            seq in any::<u32>(),
        ) {
            let mut packet = imu_packet();
            packet.seq = seq;
            packet.samples = samples.into_iter().collect();
            let message = Message::ImuPacket(packet);
            let mut buf = [0u8; 250];
            let len = encode(&message, &mut buf).unwrap();
            prop_assert_eq!(decode(&buf[..len]).unwrap().1, message);
        }
    }
}
