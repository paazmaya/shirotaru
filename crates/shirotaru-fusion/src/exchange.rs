//! Session exchange: the `…_meta.json` document and the ZIP that carries it
//! with the CSV (plan.md §7, decisions Q10, D46, D47).

use std::io::{Cursor, Read, Write};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::calib::Calibration;
use crate::csvfmt::{CsvError, SchemaVersion, read_csv, write_csv};
use crate::session::SessionData;

/// Version of the metadata document.
pub const META_SCHEMA: u32 = 1;
/// Largest metadata document accepted, bytes.
const MAX_META_BYTES: u64 = 16 * 1024 * 1024;

/// Magnetometer settings of one end, for the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagSettings {
    /// Output data rate, Hz.
    pub odr_hz: u8,
    /// Full-scale range, milligauss.
    pub range_mg: u16,
}

/// The `…_meta.json` document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionMeta {
    /// Document version, [`META_SCHEMA`].
    pub schema: u32,
    /// Session UUID; importing the metadata keeps it.
    pub session_id: String,
    /// User-visible name.
    pub name: String,
    /// Notes.
    pub notes: String,
    /// Start time, ISO 8601 with offset.
    pub started_at: String,
    /// UUID of the reference this session followed, even if unresolved here.
    pub reference_uuid: Option<String>,
    /// Timing snapshot (frozen time warp) of a follow-up.
    pub timing_snapshot: Option<serde_json::Value>,
    /// Scoring options snapshot of a follow-up.
    pub scoring_snapshot: Option<serde_json::Value>,
    /// Saved scores and their coverage.
    pub saved_scores: Option<serde_json::Value>,
    /// Calibration in force: floor-zero, gyro offsets, magnetic calibration,
    /// ranges, heading offset and the stored shomen field.
    pub calibration: Calibration,
    /// Magnetometer ODR and range per end.
    pub magnetometers: [Option<MagSettings>; 2],
    /// Gateway firmware version.
    pub firmware_version: String,
    /// App version.
    pub app_version: String,
    /// Intervals in which the kata reference clock was paused, µs.
    pub reference_pauses_us: Vec<[i64; 2]>,
}

impl SessionMeta {
    /// A minimal document for `session_id` with the given calibration.
    pub fn new(
        session_id: impl Into<String>,
        started_at: impl Into<String>,
        calibration: Calibration,
    ) -> Self {
        SessionMeta {
            schema: META_SCHEMA,
            session_id: session_id.into(),
            name: String::new(),
            notes: String::new(),
            started_at: started_at.into(),
            reference_uuid: None,
            timing_snapshot: None,
            scoring_snapshot: None,
            saved_scores: None,
            calibration,
            magnetometers: [None, None],
            firmware_version: String::new(),
            app_version: String::new(),
            reference_pauses_us: Vec::new(),
        }
    }

    /// The JSON text.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Reads the JSON text and checks the schema version.
    pub fn from_json(json: &str) -> Result<Self, ExchangeError> {
        let meta: SessionMeta =
            serde_json::from_str(json).map_err(|e| ExchangeError::Meta(e.to_string()))?;
        if meta.schema != META_SCHEMA {
            return Err(ExchangeError::Meta(format!(
                "unsupported metadata schema {}",
                meta.schema
            )));
        }
        Ok(meta)
    }
}

/// Why an export or import failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExchangeError {
    /// The CSV is bad.
    #[error(transparent)]
    Csv(#[from] CsvError),
    /// The ZIP cannot be read or written.
    #[error("zip error: {0}")]
    Zip(String),
    /// The ZIP holds no CSV file.
    #[error("the archive contains no CSV file")]
    NoCsv,
    /// The metadata cannot be used.
    #[error("metadata error: {0}")]
    Meta(String),
}

fn zip_err(e: impl std::fmt::Display) -> ExchangeError {
    ExchangeError::Zip(e.to_string())
}

/// `shirotaru_<ISO 8601 basic>` from an ISO 8601 extended time, for example
/// `2026-12-01T15:47:14+02:00` gives `shirotaru_20261201T154714+0200`. The
/// basic form has no `:`, which Windows and some Android file names reject.
pub fn file_stem(started_at: &str) -> String {
    // Only the date part loses its '-': a '-' in the time part is the sign of
    // a negative UTC offset and stays.
    let basic = match started_at.split_once('T') {
        Some((date, time)) => format!("{}T{}", date.replace('-', ""), time.replace(':', "")),
        None => started_at.replace(['-', ':'], ""),
    };
    format!("shirotaru_{basic}")
}

/// Builds the ZIP with `<stem>.csv` and `<stem>_meta.json`.
pub fn export_zip(
    data: &SessionData,
    meta: &SessionMeta,
    stem: &str,
) -> Result<Vec<u8>, ExchangeError> {
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zw.start_file(format!("{stem}.csv"), opts)
        .map_err(zip_err)?;
    write_csv(data, &mut zw)?;
    zw.start_file(format!("{stem}_meta.json"), opts)
        .map_err(zip_err)?;
    zw.write_all(meta.to_json().as_bytes()).map_err(zip_err)?;
    Ok(zw.finish().map_err(zip_err)?.into_inner())
}

/// A session read from a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// The rows.
    pub data: SessionData,
    /// The metadata; `None` for a plain CSV.
    pub meta: Option<SessionMeta>,
    /// The session's UUID: the metadata's, or the one given for a new import.
    pub session_id: String,
    /// Without metadata the replay is approximate and original calibration,
    /// lineage and scores are unknown.
    pub approximate: bool,
    /// Calibration to use: the stored one, or the standard fallback.
    pub calibration: Calibration,
    /// Schema of the CSV; v1 files are gyro-only.
    pub schema: SchemaVersion,
}

fn finish(
    data: SessionData,
    schema: SchemaVersion,
    meta: Option<SessionMeta>,
    new_uuid: &str,
) -> Imported {
    match meta {
        Some(m) => Imported {
            session_id: m.session_id.clone(),
            calibration: m.calibration.clone(),
            approximate: false,
            data,
            schema,
            meta: Some(m),
        },
        None => Imported {
            session_id: new_uuid.to_string(),
            calibration: Calibration::standard(),
            approximate: true,
            data,
            schema,
            meta: None,
        },
    }
}

/// Imports a CSV, with its metadata when given. Without metadata the session
/// gets `new_uuid` and is marked approximate.
pub fn import_csv(
    csv: &[u8],
    meta_json: Option<&str>,
    new_uuid: &str,
) -> Result<Imported, ExchangeError> {
    let meta = meta_json.map(SessionMeta::from_json).transpose()?;
    let (data, schema) = read_csv(csv)?;
    Ok(finish(data, schema, meta, new_uuid))
}

/// Imports a ZIP produced by [`export_zip`]. A ZIP without a metadata file is
/// treated like a plain CSV.
pub fn import_zip(bytes: &[u8], new_uuid: &str) -> Result<Imported, ExchangeError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(zip_err)?;
    let names: Vec<String> = archive
        .file_names()
        .filter_map(Result::ok)
        .map(|n| n.into_owned())
        .collect();
    let csv_name = names
        .iter()
        .find(|n| n.ends_with(".csv"))
        .ok_or(ExchangeError::NoCsv)?;
    let meta_name = names.iter().find(|n| n.ends_with("_meta.json"));
    let meta = match meta_name {
        Some(name) => {
            let file = archive.by_name(name).map_err(zip_err)?;
            let mut text = String::new();
            file.take(MAX_META_BYTES)
                .read_to_string(&mut text)
                .map_err(zip_err)?;
            Some(SessionMeta::from_json(&text)?)
        }
        None => None,
    };
    let file = archive.by_name(csv_name).map_err(zip_err)?;
    let (data, schema) = read_csv(file)?;
    Ok(finish(data, schema, meta, new_uuid))
}

/// Imports either a ZIP or a CSV, recognised by content.
pub fn import_session(bytes: &[u8], new_uuid: &str) -> Result<Imported, ExchangeError> {
    if bytes.starts_with(b"PK\x03\x04") {
        import_zip(bytes, new_uuid)
    } else {
        import_csv(bytes, None, new_uuid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::testing::{imu, mag};
    use shirotaru_proto::End;

    fn data() -> SessionData {
        let mut d = SessionData::default();
        d.imu.push(imu(0, End::Red, 1.0));
        d.imu.push(imu(9615, End::Red, 2.0));
        d.mag.push(mag(0, End::Blue, 3.0));
        d
    }

    fn meta() -> SessionMeta {
        let mut m = SessionMeta::new(
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            "2026-12-01T15:47:14+02:00",
            Calibration::standard(),
        );
        m.name = "Kata one".into();
        m.reference_uuid = Some("11111111-2222-4333-8444-555555555555".into());
        m.timing_snapshot = Some(serde_json::json!({"version": 1}));
        m.saved_scores =
            Some(serde_json::json!({"orientation": {"score": 81.5, "coverage": 0.97}}));
        m.magnetometers = [
            Some(MagSettings {
                odr_hz: 50,
                range_mg: 2000,
            }),
            None,
        ];
        m.reference_pauses_us = vec![[1000, 2000]];
        m
    }

    #[test]
    fn file_stems_use_the_basic_iso_format() {
        assert_eq!(
            file_stem("2026-12-01T15:47:14+02:00"),
            "shirotaru_20261201T154714+0200"
        );
        assert_eq!(
            file_stem("2026-12-01T15:47:14-05:00"),
            "shirotaru_20261201T154714-0500"
        );
        assert_eq!(
            file_stem("2026-12-01T15:47:14Z"),
            "shirotaru_20261201T154714Z"
        );
        assert!(!file_stem("2026-12-01T15:47:14+02:00").contains(':'));
        assert_eq!(file_stem("2026-12-01"), "shirotaru_20261201");
    }

    #[test]
    fn zip_round_trip_keeps_rows_metadata_and_uuid() {
        let bytes = export_zip(&data(), &meta(), "shirotaru_20261201T154714+0200").unwrap();
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let back = import_session(&bytes, "ignored-uuid").unwrap();
        assert_eq!(back.data, data());
        assert_eq!(back.meta.as_ref().unwrap(), &meta());
        assert_eq!(back.session_id, "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee");
        assert!(!back.approximate);
        assert_eq!(back.schema, SchemaVersion::V2);
        assert_eq!(back.calibration, Calibration::standard());
        // The original reference UUID survives even though it is not resolved.
        assert_eq!(
            back.meta.unwrap().reference_uuid.as_deref(),
            Some("11111111-2222-4333-8444-555555555555")
        );
        // Deterministic output for identical input.
        assert_eq!(
            bytes,
            export_zip(&data(), &meta(), "shirotaru_20261201T154714+0200").unwrap()
        );
    }

    #[test]
    fn plain_csv_gets_a_new_uuid_and_is_marked_approximate() {
        let mut csv = Vec::new();
        write_csv(&data(), &mut csv).unwrap();
        let imp = import_session(&csv, "new-uuid").unwrap();
        assert_eq!(
            (imp.session_id.as_str(), imp.approximate),
            ("new-uuid", true)
        );
        assert!(imp.meta.is_none());
        assert_eq!(imp.calibration, Calibration::standard());
        // CSV plus its metadata is treated like the ZIP contents.
        let with = import_csv(&csv, Some(&meta().to_json()), "unused").unwrap();
        assert!(!with.approximate);
        assert_eq!(with.session_id, "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee");
    }

    #[test]
    fn a_zip_without_metadata_is_a_plain_import() {
        let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
        zw.start_file("x.csv", SimpleFileOptions::default())
            .unwrap();
        write_csv(&data(), &mut zw).unwrap();
        let bytes = zw.finish().unwrap().into_inner();
        let imp = import_zip(&bytes, "fresh").unwrap();
        assert!(imp.approximate && imp.session_id == "fresh");
    }

    #[test]
    fn broken_inputs_give_typed_errors() {
        assert!(matches!(
            import_session(b"PK\x03\x04garbage", "u"),
            Err(ExchangeError::Zip(_))
        ));
        let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
        zw.start_file("readme.txt", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"hello").unwrap();
        let no_csv = zw.finish().unwrap().into_inner();
        assert_eq!(import_zip(&no_csv, "u").unwrap_err(), ExchangeError::NoCsv);
        assert!(ExchangeError::NoCsv.to_string().contains("no CSV"));

        assert!(matches!(
            import_session(b"a,b\n", "u"),
            Err(ExchangeError::Csv(CsvError::UnknownHeader))
        ));
        let bad_meta = import_csv(b"", Some("{not json"), "u").unwrap_err();
        assert!(matches!(bad_meta, ExchangeError::Meta(_)));
        let future = meta().to_json().replace("\"schema\": 1", "\"schema\": 2");
        assert!(
            matches!(SessionMeta::from_json(&future), Err(ExchangeError::Meta(m)) if m.contains("unsupported"))
        );

        let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
        zw.start_file("a.csv", SimpleFileOptions::default())
            .unwrap();
        write_csv(&data(), &mut zw).unwrap();
        zw.start_file("a_meta.json", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(b"{}").unwrap();
        let bad = zw.finish().unwrap().into_inner();
        assert!(matches!(import_zip(&bad, "u"), Err(ExchangeError::Meta(_))));
    }

    #[test]
    fn v1_csv_inside_a_zip_imports_gyro_only() {
        let v1 = format!("{}\n", crate::csvfmt::HEADER_V1.join(","));
        let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
        zw.start_file("old.csv", SimpleFileOptions::default())
            .unwrap();
        zw.write_all(v1.as_bytes()).unwrap();
        let bytes = zw.finish().unwrap().into_inner();
        let imp = import_zip(&bytes, "u").unwrap();
        assert_eq!(imp.schema, SchemaVersion::V1);
        assert!(imp.data.mag.is_empty());
    }
}
