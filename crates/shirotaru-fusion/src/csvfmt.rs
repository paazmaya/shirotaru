//! CSV export and import, schema v2 with v1 read support (plan.md §7).
//!
//! RFC 4180, `.` as decimal separator, UTF-8, no comment lines. The schema
//! version is identified by the exact header row. Raw columns preserve the
//! exact counts; the SI columns are in the calibrated body frame.

use std::io::{Read, Write};

use csv::{ReaderBuilder, StringRecord, Terminator, WriterBuilder};
use shirotaru_proto::End;
use thiserror::Error;

use crate::calib::Calibration;
use crate::session::{EventKind, EventRow, ImuRow, MagRow, SessionData};

/// Header row of schema v2.
pub const HEADER_V2: [&str; 21] = [
    "t_us", "end", "ax_raw", "ay_raw", "az_raw", "gx_raw", "gy_raw", "gz_raw", "ax_mps2",
    "ay_mps2", "az_mps2", "gx_radps", "gy_radps", "gz_radps", "mx_raw", "my_raw", "mz_raw",
    "mx_ut", "my_ut", "mz_ut", "event",
];

/// Header row of schema v1 (no magnetometer columns).
pub const HEADER_V1: [&str; 15] = [
    "t_us", "end", "ax_raw", "ay_raw", "az_raw", "gx_raw", "gy_raw", "gz_raw", "ax_mps2",
    "ay_mps2", "az_mps2", "gx_radps", "gy_radps", "gz_radps", "event",
];

/// Which schema a file uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaVersion {
    /// Gyro-only, no magnetometer columns.
    V1,
    /// With magnetometer columns.
    V2,
}

/// What is wrong with one row.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RowError {
    /// The row has the wrong number of columns.
    #[error("expected {expected} columns, found {found}")]
    ColumnCount {
        /// Columns of the header.
        expected: usize,
        /// Columns found.
        found: usize,
    },
    /// `t_us` is not an integer.
    #[error("t_us is not an integer: {0:?}")]
    BadTime(String),
    /// `end` is neither `red` nor `blue`.
    #[error("end must be red or blue, found {0:?}")]
    BadEnd(String),
    /// A numeric cell cannot be read.
    #[error("column {column} is not a number: {text:?}")]
    BadNumber {
        /// Column name.
        column: &'static str,
        /// The cell.
        text: String,
    },
    /// A float cell is NaN or infinite.
    #[error("column {0} is not finite")]
    NotFinite(&'static str),
    /// An `event` value that is not known.
    #[error("unknown event {0:?}")]
    BadEvent(String),
    /// Sensor and event cells, or IMU and magnetometer cells, in one row.
    #[error("a row holds either an event, IMU values or magnetometer values")]
    MixedRow,
    /// A row with no values at all.
    #[error("the row has no values")]
    EmptyRow,
    /// A sensor row with only some of its columns.
    #[error("the row is missing some of its values")]
    Incomplete,
    /// A sensor row with neither raw nor SI values.
    #[error("the row has no raw or SI values")]
    MissingValues,
    /// Timestamps of one stream and end do not increase.
    #[error("timestamp {t_us} µs does not increase in the {stream} stream of the {end}")]
    NonMonotonic {
        /// `imu` or `magnetometer`.
        stream: &'static str,
        /// `red` or `blue`.
        end: &'static str,
        /// Offending time.
        t_us: i64,
    },
}

/// CSV import and export errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CsvError {
    /// A bad row, with its 1-based line number.
    #[error("line {line}: {kind}")]
    Row {
        /// Line of the file.
        line: u64,
        /// What is wrong.
        kind: RowError,
    },
    /// The header row matches neither schema.
    #[error("the header row is not a Shirotaru CSV header")]
    UnknownHeader,
    /// The file has no header row.
    #[error("the file is empty")]
    Empty,
    /// The input could not be read.
    #[error("read error: {0}")]
    Read(String),
    /// The output could not be written.
    #[error("write error: {0}")]
    Write(String),
}

fn end_name(end: End) -> &'static str {
    match end {
        End::Red => "red",
        End::Blue => "blue",
    }
}

fn row_err(line: u64, kind: RowError) -> CsvError {
    CsvError::Row { line, kind }
}

// ------------------------------------------------------------------ export

/// Writes `data` as schema v2, interleaved by time. At equal times events
/// come first, then IMU rows, then magnetometer rows.
pub fn write_csv<W: Write>(data: &SessionData, out: W) -> Result<(), CsvError> {
    let mut w = WriterBuilder::new()
        .terminator(Terminator::CRLF)
        .from_writer(out);
    let werr = |e: csv::Error| CsvError::Write(e.to_string());
    w.write_record(HEADER_V2).map_err(werr)?;
    let (mut e, mut i, mut m) = (0, 0, 0);
    loop {
        let te = data.events.get(e).map(|r| r.t_us);
        let ti = data.imu.get(i).map(|r| r.t_us);
        let tm = data.mag.get(m).map(|r| r.t_us);
        let next = [te, ti, tm].into_iter().flatten().min();
        let Some(t) = next else {
            break;
        };
        let mut cells = vec![String::new(); HEADER_V2.len()];
        cells[0] = t.to_string();
        if te == Some(t) {
            let r = &data.events[e];
            cells[20] = r.kind.as_str().to_string();
            e += 1;
        } else if ti == Some(t) {
            let r = &data.imu[i];
            cells[1] = end_name(r.end).to_string();
            if let Some(raw) = r.raw {
                // Wire order is gx gy gz ax ay az; the file lists ax first.
                for (k, v) in [raw[3], raw[4], raw[5], raw[0], raw[1], raw[2]]
                    .iter()
                    .enumerate()
                {
                    cells[2 + k] = v.to_string();
                }
            }
            for k in 0..3 {
                cells[8 + k] = r.accel[k].to_string();
                cells[11 + k] = r.gyro[k].to_string();
            }
            i += 1;
        } else {
            let r = &data.mag[m];
            cells[1] = end_name(r.end).to_string();
            if let Some(raw) = r.raw {
                for (k, v) in raw.iter().enumerate() {
                    cells[14 + k] = v.to_string();
                }
            }
            for (k, v) in r.field_ut.iter().enumerate() {
                cells[17 + k] = v.to_string();
            }
            m += 1;
        }
        w.write_record(&cells).map_err(werr)?;
    }
    w.flush().map_err(|e| CsvError::Write(e.to_string()))
}

/// The CSV as a string.
pub fn to_csv_string(data: &SessionData) -> Result<String, CsvError> {
    let mut buf = Vec::new();
    write_csv(data, &mut buf)?;
    String::from_utf8(buf).map_err(|e| CsvError::Write(e.to_string()))
}

// ------------------------------------------------------------------ import

fn parse_i16(text: &str, column: &'static str) -> Result<i16, RowError> {
    text.parse().map_err(|_| RowError::BadNumber {
        column,
        text: text.to_string(),
    })
}

fn parse_f64(text: &str, column: &'static str) -> Result<f64, RowError> {
    let v: f64 = text.parse().map_err(|_| RowError::BadNumber {
        column,
        text: text.to_string(),
    })?;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(RowError::NotFinite(column))
    }
}

/// Reads `n` consecutive cells starting at `at`: all present, all empty, or
/// an error for a partial group.
fn group<T>(
    cells: &StringRecord,
    at: usize,
    n: usize,
    names: &[&'static str],
    parse: impl Fn(&str, &'static str) -> Result<T, RowError>,
) -> Result<Option<Vec<T>>, RowError> {
    let present = (at..at + n).filter(|&k| !cells[k].is_empty()).count();
    match present {
        0 => Ok(None),
        p if p == n => (0..n)
            .map(|k| parse(&cells[at + k], names[k]))
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        _ => Err(RowError::Incomplete),
    }
}

/// Streaming CSV reader: rows are validated and appended to a
/// [`SessionData`] in chunks, so large files do not exhaust memory.
pub struct CsvReader<R: Read> {
    reader: csv::Reader<R>,
    version: SchemaVersion,
    last: [[Option<i64>; 2]; 2],
    fallback: Calibration,
}

impl<R: Read> CsvReader<R> {
    /// Reads and checks the header row.
    pub fn new(input: R) -> Result<Self, CsvError> {
        let mut reader = ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(input);
        let mut header = StringRecord::new();
        let got = reader
            .read_record(&mut header)
            .map_err(|e| CsvError::Read(e.to_string()))?;
        if !got {
            return Err(CsvError::Empty);
        }
        let cells: Vec<&str> = header.iter().collect();
        let version = if cells == HEADER_V2 {
            SchemaVersion::V2
        } else if cells == HEADER_V1 {
            SchemaVersion::V1
        } else {
            return Err(CsvError::UnknownHeader);
        };
        Ok(CsvReader {
            reader,
            version,
            last: [[None; 2]; 2],
            fallback: Calibration::standard(),
        })
    }

    /// The schema of the file.
    pub fn version(&self) -> SchemaVersion {
        self.version
    }

    /// Reads up to `max_rows` data rows into `out`; returns how many rows
    /// were read (0 at the end of the file).
    pub fn read_chunk(
        &mut self,
        max_rows: usize,
        out: &mut SessionData,
    ) -> Result<usize, CsvError> {
        let mut rec = StringRecord::new();
        let mut n = 0;
        while n < max_rows {
            let got = self
                .reader
                .read_record(&mut rec)
                .map_err(|e| CsvError::Read(e.to_string()))?;
            if !got {
                break;
            }
            let line = rec.position().map_or(0, |p| p.line());
            self.row(&rec, out).map_err(|kind| row_err(line, kind))?;
            n += 1;
        }
        Ok(n)
    }

    fn check_time(&mut self, stream: usize, end: End, t_us: i64) -> Result<(), RowError> {
        let slot = &mut self.last[stream][end.index()];
        if slot.is_some_and(|l| t_us <= l) {
            return Err(RowError::NonMonotonic {
                stream: if stream == 0 { "imu" } else { "magnetometer" },
                end: end_name(end),
                t_us,
            });
        }
        *slot = Some(t_us);
        Ok(())
    }

    fn row(&mut self, rec: &StringRecord, out: &mut SessionData) -> Result<(), RowError> {
        let expected = if self.version == SchemaVersion::V2 {
            HEADER_V2.len()
        } else {
            HEADER_V1.len()
        };
        if rec.len() != expected {
            return Err(RowError::ColumnCount {
                expected,
                found: rec.len(),
            });
        }
        let event_col = expected - 1;
        let t_us: i64 = rec[0]
            .parse()
            .map_err(|_| RowError::BadTime(rec[0].to_string()))?;
        let has_event = !rec[event_col].is_empty();
        let imu_any = (2..14).any(|k| !rec[k].is_empty());
        let mag_any = self.version == SchemaVersion::V2 && (14..20).any(|k| !rec[k].is_empty());
        if usize::from(has_event) + usize::from(imu_any) + usize::from(mag_any) > 1 {
            return Err(RowError::MixedRow);
        }
        if has_event {
            if !rec[1].is_empty() {
                return Err(RowError::MixedRow);
            }
            let kind = EventKind::parse(&rec[event_col])
                .ok_or_else(|| RowError::BadEvent(rec[event_col].to_string()))?;
            out.events.push(EventRow { t_us, kind });
            return Ok(());
        }
        if !imu_any && !mag_any {
            return Err(RowError::EmptyRow);
        }
        let end = match &rec[1] {
            "red" => End::Red,
            "blue" => End::Blue,
            other => return Err(RowError::BadEnd(other.to_string())),
        };
        if imu_any {
            self.imu_row(rec, t_us, end, out)
        } else {
            self.mag_row(rec, t_us, end, out)
        }
    }

    fn imu_row(
        &mut self,
        rec: &StringRecord,
        t_us: i64,
        end: End,
        out: &mut SessionData,
    ) -> Result<(), RowError> {
        const RAW: [&str; 6] = ["ax_raw", "ay_raw", "az_raw", "gx_raw", "gy_raw", "gz_raw"];
        const SI: [&str; 6] = [
            "ax_mps2", "ay_mps2", "az_mps2", "gx_radps", "gy_radps", "gz_radps",
        ];
        let raw = group(rec, 2, 6, &RAW, parse_i16)?;
        let si = group(rec, 8, 6, &SI, parse_f64)?;
        self.check_time(0, end, t_us)?;
        let raw_wire = raw.as_ref().map(|r| [r[3], r[4], r[5], r[0], r[1], r[2]]);
        let (accel, gyro) = match (&si, raw_wire) {
            (Some(v), _) => ([v[0], v[1], v[2]], [v[3], v[4], v[5]]),
            (None, Some(w)) => {
                let (a, g) = self.fallback.imu_to_body(end, w);
                (a.into(), g.into())
            }
            (None, None) => return Err(RowError::MissingValues),
        };
        let clipped = raw_wire.is_some_and(|w| w.iter().any(|v| *v == i16::MAX || *v == i16::MIN));
        out.imu.push(ImuRow {
            t_us,
            end,
            raw: raw_wire,
            accel,
            gyro,
            clipped,
        });
        Ok(())
    }

    fn mag_row(
        &mut self,
        rec: &StringRecord,
        t_us: i64,
        end: End,
        out: &mut SessionData,
    ) -> Result<(), RowError> {
        const RAW: [&str; 3] = ["mx_raw", "my_raw", "mz_raw"];
        const UT: [&str; 3] = ["mx_ut", "my_ut", "mz_ut"];
        let raw = group(rec, 14, 3, &RAW, parse_i16)?;
        let ut = group(rec, 17, 3, &UT, parse_f64)?;
        self.check_time(1, end, t_us)?;
        let raw: Option<[i16; 3]> = raw.map(|r| [r[0], r[1], r[2]]);
        let field_ut = match (&ut, raw) {
            (Some(v), _) => [v[0], v[1], v[2]],
            (None, Some(r)) => self.fallback.mag_to_body(end, r).into(),
            (None, None) => return Err(RowError::MissingValues),
        };
        out.mag.push(MagRow {
            t_us,
            end,
            raw,
            field_ut,
            overflow: false,
        });
        Ok(())
    }
}

/// Reads a whole file.
pub fn read_csv<R: Read>(input: R) -> Result<(SessionData, SchemaVersion), CsvError> {
    let mut reader = CsvReader::new(input)?;
    let mut data = SessionData::default();
    while reader.read_chunk(4096, &mut data)? > 0 {}
    Ok((data, reader.version()))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::session::testing::{imu, mag};
    use crate::synth::{SimConfig, Trajectory, simulate};

    fn sample() -> SessionData {
        let mut s = SessionData::default();
        s.events.push(EventRow {
            t_us: 0,
            kind: EventKind::SessionZero,
        });
        s.imu.push(imu(0, End::Red, 1.5));
        s.imu.push(imu(0, End::Blue, -2.0));
        s.mag.push(mag(0, End::Red, 12.0));
        s.imu.push(imu(9615, End::Red, 3.0));
        s.events.push(EventRow {
            t_us: 9000,
            kind: EventKind::PressStart,
        });
        s.mag.push(mag(20000, End::Blue, 7.0));
        s
    }

    #[test]
    fn header_and_ordering_follow_the_spec() {
        let text = to_csv_string(&sample()).unwrap();
        let mut lines = text.split("\r\n");
        assert_eq!(
            lines.next().unwrap(),
            "t_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,az_mps2,gx_radps,gy_radps,gz_radps,mx_raw,my_raw,mz_raw,mx_ut,my_ut,mz_ut,event"
        );
        let kinds: Vec<String> = lines
            .filter(|l| !l.is_empty())
            .map(|l| {
                let c: Vec<&str> = l.split(',').collect();
                format!(
                    "{}:{}",
                    c[0],
                    if !c[20].is_empty() {
                        c[20]
                    } else if !c[2].is_empty() {
                        "imu"
                    } else {
                        "mag"
                    }
                )
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "0:session_zero",
                "0:imu",
                "0:imu",
                "0:mag",
                "9000:press_start",
                "9615:imu",
                "20000:mag"
            ]
        );
    }

    #[test]
    fn export_then_import_is_exact() {
        let original = sample();
        let (back, version) = read_csv(to_csv_string(&original).unwrap().as_bytes()).unwrap();
        assert_eq!(version, SchemaVersion::V2);
        assert_eq!(back, original);
    }

    #[test]
    fn a_simulated_session_round_trips_bit_exactly() {
        let data = simulate(&Trajectory::tumble(), &SimConfig::realistic(3.0, 5))
            .to_session(&Calibration::standard());
        let (back, _) = read_csv(to_csv_string(&data).unwrap().as_bytes()).unwrap();
        assert_eq!(back.imu.len(), data.imu.len());
        for (a, b) in data.imu.iter().zip(&back.imu) {
            assert_eq!(a.raw, b.raw);
            assert_eq!(a.accel.map(f64::to_bits), b.accel.map(f64::to_bits));
            assert_eq!(a.gyro.map(f64::to_bits), b.gyro.map(f64::to_bits));
        }
        for (a, b) in data.mag.iter().zip(&back.mag) {
            assert_eq!((a.raw, a.t_us), (b.raw, b.t_us));
            assert_eq!(a.field_ut.map(f64::to_bits), b.field_ut.map(f64::to_bits));
        }
    }

    #[test]
    fn lf_line_endings_and_chunked_reading_give_the_same_rows() {
        let text = to_csv_string(&sample()).unwrap().replace("\r\n", "\n");
        let (whole, _) = read_csv(text.as_bytes()).unwrap();
        let mut reader = CsvReader::new(text.as_bytes()).unwrap();
        let mut chunked = SessionData::default();
        let mut sizes = Vec::new();
        loop {
            let n = reader.read_chunk(2, &mut chunked).unwrap();
            if n == 0 {
                break;
            }
            sizes.push(n);
        }
        assert_eq!(sizes, vec![2, 2, 2, 1]);
        assert_eq!(chunked, whole);
    }

    /// One schema-v2 row from `(column, value)` pairs; other cells are empty.
    fn row2(cells: &[(usize, &str)]) -> String {
        let mut v = vec![""; HEADER_V2.len()];
        for (i, s) in cells {
            v[*i] = s;
        }
        v.join(",") + "\n"
    }

    fn row1(cells: &[(usize, &str)]) -> String {
        let mut v = vec![""; HEADER_V1.len()];
        for (i, s) in cells {
            v[*i] = s;
        }
        v.join(",") + "\n"
    }

    /// A complete IMU row (raw and SI) at `t` for `end`.
    fn good_imu(t: &str, end: &str) -> String {
        row2(&[
            (0, t),
            (1, end),
            (2, "0"),
            (3, "0"),
            (4, "2048"),
            (5, "0"),
            (6, "0"),
            (7, "0"),
            (8, "0"),
            (9, "0"),
            (10, "9.8"),
            (11, "0"),
            (12, "0"),
            (13, "0"),
        ])
    }

    fn with_header(rows: &str) -> String {
        format!("{}\n{rows}", HEADER_V2.join(","))
    }

    #[test]
    fn v1_files_import_as_gyro_only() {
        let mut text = format!("{}\n", HEADER_V1.join(","));
        text += &row1(&[(0, "0"), (14, "session_zero")]);
        text += &row1(&[
            (0, "0"),
            (1, "red"),
            (2, "0"),
            (3, "0"),
            (4, "2048"),
            (5, "10"),
            (6, "0"),
            (7, "0"),
            (8, "0"),
            (9, "0"),
            (10, "9.8"),
            (11, "0.1"),
            (12, "0"),
            (13, "0"),
        ]);
        text += &row1(&[
            (0, "9615"),
            (1, "blue"),
            (2, "0"),
            (3, "0"),
            (4, "2048"),
            (5, "0"),
            (6, "0"),
            (7, "0"),
        ]);
        let (data, v) = read_csv(text.as_bytes()).unwrap();
        assert_eq!(v, SchemaVersion::V1);
        assert_eq!(
            (data.imu.len(), data.mag.len(), data.events.len()),
            (2, 0, 1)
        );
        assert_eq!(data.imu[0].raw, Some([10, 0, 0, 0, 0, 2048]));
        assert_eq!(data.imu[0].gyro, [0.1, 0.0, 0.0]);
        // A v1 row cannot carry magnetometer columns: the row is too short.
        let bad = format!("{}\n{}", HEADER_V1.join(","), row2(&[(0, "1")]));
        assert!(matches!(
            read_csv(bad.as_bytes()),
            Err(CsvError::Row {
                kind: RowError::ColumnCount {
                    expected: 15,
                    found: 21
                },
                ..
            })
        ));
    }

    #[test]
    fn raw_only_rows_use_the_standard_ranges() {
        let text = with_header(
            &(row2(&[
                (0, "0"),
                (1, "red"),
                (4, "2048"),
                (2, "0"),
                (3, "0"),
                (5, "0"),
                (6, "0"),
                (7, "0"),
            ]) + &row2(&[(0, "0"), (1, "red"), (14, "100"), (15, "0"), (16, "0")])),
        );
        let (data, _) = read_csv(text.as_bytes()).unwrap();
        assert!((data.imu[0].accel[2] - 2048.0 * 16.0 * 9.80665 / 32768.0).abs() < 1e-9);
        assert!((data.mag[0].field_ut[0] - 100.0 * 100.0 / 12000.0).abs() < 1e-9);
        // SI-only rows (a plain CSV from another tool) keep their values.
        let si_only = with_header(&row2(&[
            (0, "5"),
            (1, "blue"),
            (8, "0"),
            (9, "0"),
            (10, "9.81"),
            (11, "0"),
            (12, "0"),
            (13, "0"),
        ]));
        let (data, _) = read_csv(si_only.as_bytes()).unwrap();
        assert_eq!((data.imu[0].raw, data.imu[0].accel[2]), (None, 9.81));
        let ut_only = with_header(&row2(&[
            (0, "5"),
            (1, "blue"),
            (17, "1"),
            (18, "2"),
            (19, "3"),
        ]));
        let (data, _) = read_csv(ut_only.as_bytes()).unwrap();
        assert_eq!(
            (data.mag[0].raw, data.mag[0].field_ut),
            (None, [1.0, 2.0, 3.0])
        );
    }

    fn err_of(rows: &str) -> CsvError {
        read_csv(with_header(rows).as_bytes()).unwrap_err()
    }

    fn kind(e: &CsvError) -> (u64, &RowError) {
        match e {
            CsvError::Row { line, kind } => (*line, kind),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn bad_rows_are_rejected_with_their_line_number() {
        let imu_with = |col: usize, value: &str| {
            let mut cells = vec![
                (0, "1"),
                (1, "red"),
                (2, "0"),
                (3, "0"),
                (4, "2048"),
                (5, "0"),
                (6, "0"),
                (7, "0"),
                (8, "0"),
                (9, "0"),
                (10, "9.8"),
                (11, "0"),
                (12, "0"),
                (13, "0"),
            ];
            cells[col] = (col, value);
            row2(&cells)
        };
        type Check = fn(&RowError) -> bool;
        let cases: Vec<(String, Check)> = vec![
            ("1,red,1,2\n".to_string(), |k| {
                matches!(
                    k,
                    RowError::ColumnCount {
                        expected: 21,
                        found: 4
                    }
                )
            }),
            (imu_with(0, "x"), |k| matches!(k, RowError::BadTime(_))),
            (imu_with(1, "green"), |k| matches!(k, RowError::BadEnd(_))),
            (imu_with(1, ""), |k| matches!(k, RowError::BadEnd(_))),
            (imu_with(4, "abc"), |k| {
                matches!(
                    k,
                    RowError::BadNumber {
                        column: "az_raw",
                        ..
                    }
                )
            }),
            (imu_with(4, "99999"), |k| {
                matches!(k, RowError::BadNumber { .. })
            }),
            (imu_with(10, "NaN"), |k| {
                matches!(k, RowError::NotFinite("az_mps2"))
            }),
            (imu_with(10, "inf"), |k| matches!(k, RowError::NotFinite(_))),
            (imu_with(10, ""), |k| matches!(k, RowError::Incomplete)),
            (row2(&[(0, "1"), (20, "boom")]), |k| {
                matches!(k, RowError::BadEvent(_))
            }),
            (row2(&[(0, "1"), (1, "red"), (20, "press_end")]), |k| {
                matches!(k, RowError::MixedRow)
            }),
            (row2(&[(0, "1"), (2, "0"), (20, "press_end")]), |k| {
                matches!(k, RowError::MixedRow)
            }),
            (row2(&[(0, "1"), (1, "red"), (2, "0"), (14, "1")]), |k| {
                matches!(k, RowError::MixedRow)
            }),
            (row2(&[(0, "1"), (1, "red")]), |k| {
                matches!(k, RowError::EmptyRow)
            }),
            (row2(&[(0, "1"), (1, "red"), (14, "1"), (15, "2")]), |k| {
                matches!(k, RowError::Incomplete)
            }),
            (
                row2(&[(0, "1"), (1, "red"), (14, "1"), (15, "2"), (16, "x")]),
                |k| {
                    matches!(
                        k,
                        RowError::BadNumber {
                            column: "mz_raw",
                            ..
                        }
                    )
                },
            ),
        ];
        let good = good_imu("0", "red");
        for (rows, check) in cases {
            let e = err_of(&format!("{good}{rows}"));
            let (line, k) = kind(&e);
            assert!(check(k), "{rows:?} -> {e:?}");
            assert_eq!(line, 3, "the header is line 1");
            assert!(e.to_string().starts_with("line 3: "));
        }
        let e = err_of(&format!("{good}{}", row2(&[(0, "2"), (1, "blue")])));
        assert_eq!(kind(&e), (3, &RowError::EmptyRow));
        // Raw columns alone are complete enough, SI alone too, neither is not.
        let none = row2(&[
            (0, "1"),
            (1, "red"),
            (2, "1"),
            (3, "1"),
            (4, "1"),
            (5, "1"),
            (6, "1"),
            (7, "1"),
        ]);
        assert!(read_csv(with_header(&none).as_bytes()).is_ok());
        let nothing = row2(&[(0, "1"), (1, "red"), (14, "1"), (15, "1"), (16, "1")]);
        assert!(read_csv(with_header(&nothing).as_bytes()).is_ok());
    }

    #[test]
    fn non_monotonic_timestamps_are_a_validation_error() {
        let a = good_imu("10", "red");
        let b = good_imu("10", "blue");
        assert!(
            read_csv(with_header(&format!("{a}{b}")).as_bytes()).is_ok(),
            "ends are independent"
        );
        let e = err_of(&format!("{a}{a}"));
        let (line, k) = kind(&e);
        assert_eq!(line, 3);
        assert_eq!(
            *k,
            RowError::NonMonotonic {
                stream: "imu",
                end: "red",
                t_us: 10
            }
        );
        let m = row2(&[(0, "10"), (1, "blue"), (14, "1"), (15, "2"), (16, "3")]);
        let e = err_of(&format!("{m}{m}"));
        assert!(matches!(
            kind(&e).1,
            RowError::NonMonotonic {
                stream: "magnetometer",
                end: "blue",
                ..
            }
        ));
        let m_red = row2(&[(0, "10"), (1, "red"), (14, "1"), (15, "2"), (16, "3")]);
        assert!(
            read_csv(with_header(&format!("{a}{m_red}")).as_bytes()).is_ok(),
            "streams are independent"
        );
        assert!(RowError::MissingValues.to_string().contains("no raw"));
    }

    #[test]
    fn rows_without_raw_or_si_values_are_rejected() {
        // A sensor row needs at least one complete group: this cannot be built
        // from valid cells, so exercise the branch through the parser directly.
        let header = HEADER_V2.join(",");
        let mut r = CsvReader::new(header.as_bytes()).unwrap();
        let mut out = SessionData::default();
        let rec = StringRecord::from(vec![""; HEADER_V2.len()]);
        assert_eq!(
            r.imu_row(&rec, 1, End::Red, &mut out),
            Err(RowError::MissingValues)
        );
        assert_eq!(
            r.mag_row(&rec, 1, End::Red, &mut out),
            Err(RowError::MissingValues)
        );
    }

    #[test]
    fn headers_must_match_exactly() {
        assert_eq!(read_csv("".as_bytes()).err(), Some(CsvError::Empty));
        assert_eq!(
            read_csv("a,b,c\n".as_bytes()).err(),
            Some(CsvError::UnknownHeader)
        );
        let swapped = HEADER_V2
            .iter()
            .rev()
            .cloned()
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(
            read_csv(swapped.as_bytes()).err(),
            Some(CsvError::UnknownHeader)
        );
        let only_header = HEADER_V2.join(",");
        let (data, _) = read_csv(only_header.as_bytes()).unwrap();
        assert!(data.is_empty());
        assert!(CsvError::Empty.to_string().contains("empty"));
    }

    #[test]
    fn io_failures_surface_as_typed_errors() {
        struct Failing;
        impl Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("unplugged"))
            }
        }
        assert!(
            matches!(CsvReader::new(Failing).err(), Some(CsvError::Read(m)) if m.contains("unplugged"))
        );
        struct FailsLater(bool);
        impl Read for FailsLater {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                if self.0 {
                    return Err(std::io::Error::other("cut"));
                }
                self.0 = true;
                let h = format!("{}\n", HEADER_V2.join(","));
                buf[..h.len()].copy_from_slice(h.as_bytes());
                Ok(h.len())
            }
        }
        let mut r = CsvReader::new(FailsLater(false)).unwrap();
        let mut d = SessionData::default();
        assert!(matches!(r.read_chunk(10, &mut d), Err(CsvError::Read(_))));
        struct FailsWrite;
        impl Write for FailsWrite {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Err(std::io::Error::other("full"))
            }
        }
        assert!(matches!(
            write_csv(&sample(), FailsWrite),
            Err(CsvError::Write(_))
        ));
        assert!(matches!(
            write_csv(&SessionData::default(), FailsWrite),
            Err(CsvError::Write(_))
        ));
    }

    fn arb_session() -> impl Strategy<Value = SessionData> {
        let end = prop_oneof![Just(End::Red), Just(End::Blue)];
        let imu_row = (
            end.clone(),
            prop::array::uniform6(any::<i16>()),
            prop::array::uniform3(-1.0e4f64..1.0e4),
            prop::array::uniform3(-50.0f64..50.0),
        )
            .prop_map(|(end, raw, accel, gyro)| (end, raw, accel, gyro));
        let mag_row = (
            end,
            prop::array::uniform3(any::<i16>()),
            prop::array::uniform3(-1.0e3f64..1.0e3),
        );
        (
            prop::collection::vec(imu_row, 0..30),
            prop::collection::vec(mag_row, 0..30),
            prop::collection::vec(0usize..6, 0..5),
        )
            .prop_map(|(imus, mags, events)| {
                let mut s = SessionData::default();
                for (i, (end, raw, accel, gyro)) in imus.into_iter().enumerate() {
                    let clipped = raw.iter().any(|v| *v == i16::MAX || *v == i16::MIN);
                    s.imu.push(ImuRow {
                        t_us: i as i64 * 9615,
                        end,
                        raw: Some(raw),
                        accel,
                        gyro,
                        clipped,
                    });
                }
                // One timestamp per row keeps each stream strictly increasing.
                s.imu.sort_by_key(|r| r.t_us);
                for (i, (end, raw, field)) in mags.into_iter().enumerate() {
                    s.mag.push(MagRow {
                        t_us: i as i64 * 20000,
                        end,
                        raw: Some(raw),
                        field_ut: field,
                        overflow: false,
                    });
                }
                for (i, e) in events.into_iter().enumerate() {
                    s.events.push(EventRow {
                        t_us: i as i64 * 50_000,
                        kind: EventKind::ALL[e],
                    });
                }
                s
            })
    }

    proptest! {
        #[test]
        fn any_session_round_trips(session in arb_session()) {
            let text = to_csv_string(&session).unwrap();
            let (back, _) = read_csv(text.as_bytes()).unwrap();
            prop_assert_eq!(back, session);
        }

        #[test]
        fn arbitrary_text_never_panics(text in "\\PC{0,200}") {
            let _ = read_csv(text.as_bytes());
            let with_header = format!("{}\n{text}", HEADER_V2.join(","));
            let _ = read_csv(with_header.as_bytes());
        }
    }
}
