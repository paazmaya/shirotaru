//! The one error type that crosses the bridge (plan.md Phase 2, FFI contract).

use shirotaru_fusion::csvfmt::CsvError;
use shirotaru_fusion::exchange::ExchangeError;
use shirotaru_fusion::sbo::SboError;
use thiserror::Error;

/// Every failure the Dart side can see. Dart maps each variant to a localised
/// message; the text here is for the diagnostics log.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum BridgeError {
    /// An argument could not be used (bad JSON, out-of-range number, …).
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// The gateway speaks another protocol major version: update the firmware.
    #[error("protocol major version {found} is not supported (expected {expected})")]
    ProtocolMismatch {
        /// Major version the frame carried.
        found: u8,
        /// Major version this app speaks.
        expected: u8,
    },
    /// The operation needs a pose and none exists yet.
    #[error("no pose is available yet")]
    NoPose,
    /// The operation needs a recording to be open.
    #[error("no recording is open")]
    NotRecording,
    /// A recording is already open.
    #[error("a recording is already open")]
    AlreadyRecording,
    /// The `.sbo` file cannot be read or written.
    #[error("session file error: {0}")]
    SessionFile(String),
    /// A CSV or ZIP could not be imported.
    #[error("import failed: {message}")]
    Import {
        /// What went wrong.
        message: String,
        /// One-based line of a malformed CSV row, when known.
        line: Option<u64>,
    },
    /// A session could not be exported.
    #[error("export failed: {0}")]
    Export(String),
    /// A magnetic calibration could not be fitted.
    #[error("calibration failed: {0}")]
    Calibration(String),
    /// A series key is malformed or names a series that does not exist.
    #[error("unknown series: {0}")]
    UnknownSeries(String),
}

impl From<SboError> for BridgeError {
    fn from(e: SboError) -> Self {
        BridgeError::SessionFile(e.to_string())
    }
}

impl From<ExchangeError> for BridgeError {
    fn from(e: ExchangeError) -> Self {
        let line = match &e {
            ExchangeError::Csv(CsvError::Row { line, .. }) => Some(*line),
            _ => None,
        };
        BridgeError::Import {
            message: e.to_string(),
            line,
        }
    }
}

impl From<serde_json::Error> for BridgeError {
    fn from(e: serde_json::Error) -> Self {
        BridgeError::InvalidInput(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shirotaru_fusion::csvfmt::RowError;

    #[test]
    fn source_errors_keep_their_reason_and_line() {
        let e: BridgeError = ExchangeError::Csv(CsvError::Row {
            line: 12,
            kind: RowError::EmptyRow,
        })
        .into();
        assert_eq!(
            e,
            BridgeError::Import {
                message: "line 12: the row has no values".into(),
                line: Some(12)
            }
        );
        let e: BridgeError = ExchangeError::NoCsv.into();
        assert!(matches!(e, BridgeError::Import { line: None, .. }));
        assert!(
            BridgeError::from(SboError::BadMagic)
                .to_string()
                .contains("not an .sbo file")
        );
        let json = serde_json::from_str::<u8>("x").unwrap_err();
        assert!(matches!(
            BridgeError::from(json),
            BridgeError::InvalidInput(_)
        ));
        assert!(BridgeError::NoPose.to_string().contains("pose"));
    }
}
