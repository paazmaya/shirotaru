//! The append-only binary session file, `.sbo` (plan.md §7.1).
//!
//! ```text
//! Header:  [b"SBO1"][header_len: u32 LE][header_json][crc16: u16 LE]
//! Records: [len: u16 LE][kind: u8][payload: len B][crc16: u16 LE] ...
//! ```
//!
//! Each CRC-16/IBM-3740 covers every byte of its unit before it: for the
//! header the magic, the length and the JSON, for a record the length, the
//! kind and the payload. After a crash the file is cut at the last valid
//! record boundary ([`scan`] reports it as `valid_len`).

use std::io::Write;

use serde::{Deserialize, Serialize};
use shirotaru_proto::{DeviceInfo, crc16};
use thiserror::Error;

use crate::calib::Calibration;

/// File magic.
pub const MAGIC: [u8; 4] = *b"SBO1";
/// Record kind: the exact `shirotaru-proto` frame received from the gateway.
pub const KIND_WIRE_FRAME: u8 = 0x01;
/// Record kind: a postcard-encoded [`AppMarker`].
pub const KIND_APP_MARKER: u8 = 0x02;

/// What the header stores about the session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SboHeader {
    /// Session UUID.
    pub session_id: String,
    /// Start time, ISO 8601.
    pub started_at: String,
    /// Gateway description when the session began.
    pub device_info: Option<DeviceInfo>,
    /// Floor-zero rotation, gyro offsets, per-end magnetic calibration and the
    /// full-scale ranges in force.
    pub calibration: Calibration,
    /// App version that wrote the file.
    pub app_version: String,
}

/// App-side events written between the wire frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkerKind {
    /// Session-zero.
    SessionZero,
    /// Re-zero.
    ReZero,
    /// Data is missing from here.
    GapStart,
    /// Data is present again.
    GapEnd,
    /// The heading became unreliable.
    HeadingDegradedStart,
    /// The heading is reliable again.
    HeadingDegradedEnd,
    /// The kata reference clock paused (re-zero view open).
    ReferencePauseStart,
    /// The kata reference clock resumed.
    ReferencePauseEnd,
}

/// An app-side event with its gateway time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AppMarker {
    /// What happened.
    pub kind: MarkerKind,
    /// Gateway time in microseconds.
    pub t_us: u64,
    /// For zero markers: the heading offset, radians.
    pub yaw_offset: Option<f32>,
    /// For zero markers: the captured local field in the room frame, µT.
    pub field_ut: Option<[f32; 3]>,
}

impl AppMarker {
    /// A marker without extra data.
    pub fn new(kind: MarkerKind, t_us: u64) -> Self {
        AppMarker {
            kind,
            t_us,
            yaw_offset: None,
            field_ut: None,
        }
    }
}

/// One record read back.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// The bytes of one frame.
    WireFrame(Vec<u8>),
    /// An app marker.
    Marker(AppMarker),
}

/// Why a file could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SboError {
    /// The file does not start with the magic.
    #[error("not an .sbo file")]
    BadMagic,
    /// The header is shorter than it claims.
    #[error("the header is truncated")]
    HeaderTruncated,
    /// The header CRC does not match.
    #[error("the header CRC does not match")]
    HeaderCrc,
    /// The header JSON cannot be read.
    #[error("the header is not valid: {0}")]
    HeaderJson(String),
    /// A payload larger than a record can hold.
    #[error("a record payload is limited to 65535 bytes")]
    RecordTooLarge,
    /// A write failed.
    #[error("write failed: {0}")]
    Io(String),
}

fn io_err(e: std::io::Error) -> SboError {
    SboError::Io(e.to_string())
}

/// Appends a session to any writer.
pub struct SboWriter<W: Write> {
    out: W,
    records: u64,
}

impl<W: Write> SboWriter<W> {
    /// Writes the header and returns the writer.
    pub fn new(mut out: W, header: &SboHeader) -> Result<Self, SboError> {
        let json = serde_json::to_vec(header).map_err(|e| SboError::HeaderJson(e.to_string()))?;
        let mut unit = Vec::with_capacity(json.len() + 10);
        unit.extend_from_slice(&MAGIC);
        unit.extend_from_slice(&(json.len() as u32).to_le_bytes());
        unit.extend_from_slice(&json);
        unit.extend_from_slice(&crc16(&unit).to_le_bytes());
        out.write_all(&unit).map_err(io_err)?;
        Ok(SboWriter { out, records: 0 })
    }

    fn record(&mut self, kind: u8, payload: &[u8]) -> Result<(), SboError> {
        let len = u16::try_from(payload.len()).map_err(|_| SboError::RecordTooLarge)?;
        let mut unit = Vec::with_capacity(payload.len() + 5);
        unit.extend_from_slice(&len.to_le_bytes());
        unit.push(kind);
        unit.extend_from_slice(payload);
        unit.extend_from_slice(&crc16(&unit).to_le_bytes());
        self.out.write_all(&unit).map_err(io_err)?;
        self.records += 1;
        Ok(())
    }

    /// Appends the exact bytes of a received frame.
    pub fn append_frame(&mut self, frame: &[u8]) -> Result<(), SboError> {
        self.record(KIND_WIRE_FRAME, frame)
    }

    /// Appends an app marker.
    pub fn append_marker(&mut self, marker: &AppMarker) -> Result<(), SboError> {
        let bytes = postcard::to_allocvec(marker).map_err(|e| SboError::Io(e.to_string()))?;
        self.record(KIND_APP_MARKER, &bytes)
    }

    /// Flushes the writer (called roughly once a second while recording).
    pub fn flush(&mut self) -> Result<(), SboError> {
        self.out.flush().map_err(io_err)
    }

    /// Number of records written.
    pub fn records(&self) -> u64 {
        self.records
    }

    /// The underlying writer, for example to drain an in-memory buffer.
    pub fn get_mut(&mut self) -> &mut W {
        &mut self.out
    }

    /// Gives the writer back.
    pub fn into_inner(self) -> W {
        self.out
    }
}

/// A file read as far as it is valid.
#[derive(Debug, Clone, PartialEq)]
pub struct Scan {
    /// The header.
    pub header: SboHeader,
    /// Every valid record, in order.
    pub records: Vec<Record>,
    /// Length in bytes of the valid prefix; truncate the file to this.
    pub valid_len: usize,
    /// Bytes after `valid_len` were ignored (a partial or damaged record).
    pub truncated: bool,
    /// Valid records of a kind this version does not know, skipped.
    pub unknown_records: usize,
}

/// Reads the header and every record up to the first damaged one.
pub fn scan(bytes: &[u8]) -> Result<Scan, SboError> {
    if bytes.len() < 4 || bytes[..4] != MAGIC {
        return Err(SboError::BadMagic);
    }
    if bytes.len() < 8 {
        return Err(SboError::HeaderTruncated);
    }
    let json_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let unit_end = 8usize
        .checked_add(json_len)
        .ok_or(SboError::HeaderTruncated)?;
    let crc_end = unit_end.checked_add(2).ok_or(SboError::HeaderTruncated)?;
    if bytes.len() < crc_end {
        return Err(SboError::HeaderTruncated);
    }
    let stored = u16::from_le_bytes([bytes[unit_end], bytes[unit_end + 1]]);
    if crc16(&bytes[..unit_end]) != stored {
        return Err(SboError::HeaderCrc);
    }
    let header: SboHeader = serde_json::from_slice(&bytes[8..unit_end])
        .map_err(|e| SboError::HeaderJson(e.to_string()))?;

    let mut records = Vec::new();
    let mut unknown_records = 0;
    let mut pos = crc_end;
    let mut valid_len = crc_end;
    while pos + 3 <= bytes.len() {
        let len = usize::from(u16::from_le_bytes([bytes[pos], bytes[pos + 1]]));
        let end = pos + 3 + len;
        if end + 2 > bytes.len() {
            break;
        }
        let stored = u16::from_le_bytes([bytes[end], bytes[end + 1]]);
        if crc16(&bytes[pos..end]) != stored {
            break;
        }
        let kind = bytes[pos + 2];
        let payload = &bytes[pos + 3..end];
        match kind {
            KIND_WIRE_FRAME => records.push(Record::WireFrame(payload.to_vec())),
            KIND_APP_MARKER => match postcard::from_bytes::<AppMarker>(payload) {
                Ok(m) => records.push(Record::Marker(m)),
                Err(_) => unknown_records += 1,
            },
            _ => unknown_records += 1,
        }
        pos = end + 2;
        valid_len = pos;
    }
    Ok(Scan {
        header,
        records,
        valid_len,
        truncated: valid_len < bytes.len(),
        unknown_records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> SboHeader {
        SboHeader {
            session_id: "11111111-2222-4333-8444-555555555555".into(),
            started_at: "2026-12-06T10:00:00+02:00".into(),
            device_info: None,
            calibration: Calibration::standard(),
            app_version: "0.1.0".into(),
        }
    }

    fn write(frames: usize) -> Vec<u8> {
        let mut w = SboWriter::new(Vec::new(), &header()).unwrap();
        for i in 0..frames {
            w.append_frame(&[i as u8; 20]).unwrap();
        }
        w.append_marker(&AppMarker {
            kind: MarkerKind::SessionZero,
            t_us: 1234,
            yaw_offset: Some(0.5),
            field_ut: Some([1.0, 2.0, 3.0]),
        })
        .unwrap();
        w.flush().unwrap();
        assert_eq!(w.records(), frames as u64 + 1);
        w.into_inner()
    }

    #[test]
    fn round_trips_header_frames_and_markers() {
        let bytes = write(5);
        let s = scan(&bytes).unwrap();
        assert_eq!(s.header, header());
        assert_eq!(s.records.len(), 6);
        assert_eq!(s.records[2], Record::WireFrame(vec![2; 20]));
        match &s.records[5] {
            Record::Marker(m) => {
                assert_eq!(m.kind, MarkerKind::SessionZero);
                assert_eq!(
                    (m.t_us, m.yaw_offset, m.field_ut),
                    (1234, Some(0.5), Some([1.0, 2.0, 3.0]))
                );
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(s.valid_len, bytes.len());
        assert!(!s.truncated && s.unknown_records == 0);
    }

    #[test]
    fn a_cut_file_is_truncated_at_the_last_valid_record() {
        let bytes = write(5);
        let full = scan(&bytes).unwrap();
        for cut in [1usize, 3, 10, 24] {
            let s = scan(&bytes[..bytes.len() - cut]).unwrap();
            assert!(s.truncated || cut == 0);
            assert!(s.records.len() < full.records.len());
            // The valid prefix itself scans cleanly.
            let again = scan(&bytes[..s.valid_len]).unwrap();
            assert!(!again.truncated);
            assert_eq!(again.records, s.records);
        }
    }

    #[test]
    fn a_damaged_record_ends_the_valid_part() {
        let mut bytes = write(5);
        let header_len = scan(&bytes[..bytes.len()]).unwrap().valid_len;
        assert_eq!(header_len, bytes.len());
        let first_record = {
            let json_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
            8 + json_len + 2
        };
        let flip = first_record + 3 + 20 + 3 + 3 + 5; // inside the second record's payload
        bytes[flip] ^= 0xFF;
        let s = scan(&bytes).unwrap();
        assert_eq!(s.records.len(), 1);
        assert!(s.truncated);
    }

    #[test]
    fn header_problems_are_reported() {
        assert_eq!(scan(b"").unwrap_err(), SboError::BadMagic);
        assert_eq!(scan(b"XXXXaaaa").unwrap_err(), SboError::BadMagic);
        assert_eq!(scan(b"SBO1").unwrap_err(), SboError::HeaderTruncated);
        let bytes = write(1);
        assert_eq!(scan(&bytes[..30]).unwrap_err(), SboError::HeaderTruncated);
        let mut bad = bytes.clone();
        bad[20] ^= 1;
        assert_eq!(scan(&bad).unwrap_err(), SboError::HeaderCrc);
        let mut huge = bytes.clone();
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(scan(&huge).unwrap_err(), SboError::HeaderTruncated);
        // A valid CRC around JSON that is not a header.
        let json = b"{\"nope\":1}";
        let mut unit = Vec::new();
        unit.extend_from_slice(&MAGIC);
        unit.extend_from_slice(&(json.len() as u32).to_le_bytes());
        unit.extend_from_slice(json);
        unit.extend_from_slice(&crc16(&unit).to_le_bytes());
        assert!(matches!(scan(&unit).unwrap_err(), SboError::HeaderJson(_)));
        assert!(SboError::HeaderCrc.to_string().contains("CRC"));
    }

    #[test]
    fn unknown_and_malformed_records_are_skipped_but_valid() {
        let mut w = SboWriter::new(Vec::new(), &header()).unwrap();
        w.append_frame(&[1, 2, 3]).unwrap();
        w.record(0x7F, &[9, 9]).unwrap();
        w.record(KIND_APP_MARKER, &[0xFF, 0xFF, 0xFF]).unwrap();
        w.append_frame(&[4]).unwrap();
        let s = scan(&w.into_inner()).unwrap();
        assert_eq!(s.records.len(), 2);
        assert_eq!(s.unknown_records, 2);
        assert!(!s.truncated);
    }

    #[test]
    fn oversized_payloads_and_failing_writers_are_errors() {
        let mut w = SboWriter::new(Vec::new(), &header()).unwrap();
        assert_eq!(
            w.append_frame(&vec![0u8; 70_000]),
            Err(SboError::RecordTooLarge)
        );
        assert!(w.append_frame(&vec![0u8; 65_535]).is_ok());

        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("disk full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Err(std::io::Error::other("disk full"))
            }
        }
        assert!(
            matches!(SboWriter::new(Broken, &header()), Err(SboError::Io(m)) if m.contains("disk full"))
        );
        let ok = SboWriter::new(Vec::new(), &header()).unwrap();
        let mut sink = SboWriter {
            out: Broken,
            records: ok.records,
        };
        assert!(matches!(sink.append_frame(&[1]), Err(SboError::Io(_))));
        assert!(matches!(sink.flush(), Err(SboError::Io(_))));
    }

    #[test]
    fn markers_without_extras_are_compact() {
        let m = AppMarker::new(MarkerKind::ReferencePauseEnd, 7);
        let bytes = postcard::to_allocvec(&m).unwrap();
        assert!(bytes.len() <= 4);
        assert_eq!(postcard::from_bytes::<AppMarker>(&bytes).unwrap(), m);
    }
}
