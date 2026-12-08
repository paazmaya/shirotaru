//! Small stateless helpers shared by the apps.

use shirotaru_fusion::exchange::file_stem;
use shirotaru_fusion::plane::{accuracy_pct, margin_deg};
use shirotaru_proto::{PROTO_MAJOR, PROTO_MINOR};

use crate::api::types::CoreVersions;

/// One-time setup run when the library is loaded.
#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

/// Versions of the Rust core, for the About page.
#[flutter_rust_bridge::frb(sync)]
pub fn core_versions() -> CoreVersions {
    CoreVersions {
        core: env!("CARGO_PKG_VERSION").to_string(),
        proto_major: PROTO_MAJOR,
        proto_minor: PROTO_MINOR,
    }
}

/// The error margin in degrees for a margin percentage (clamped to 1–100 %).
#[flutter_rust_bridge::frb(sync)]
pub fn margin_degrees(margin_pct: f64) -> f64 {
    margin_deg(margin_pct)
}

/// The accuracy the UI shows for a margin percentage: `100 − margin %`.
#[flutter_rust_bridge::frb(sync)]
pub fn accuracy_percent(margin_pct: f64) -> f64 {
    accuracy_pct(margin_pct)
}

/// `shirotaru_<ISO 8601 basic>` for an ISO 8601 extended start time.
#[flutter_rust_bridge::frb(sync)]
pub fn export_file_stem(started_at: String) -> String {
    file_stem(&started_at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_wrap_the_fusion_functions() {
        assert!((margin_degrees(50.0) - 22.5).abs() < 1e-12);
        assert!((accuracy_percent(20.0) - 80.0).abs() < 1e-12);
        assert_eq!(
            export_file_stem("2026-12-01T15:47:14+02:00".into()),
            "shirotaru_20261201T154714+0200"
        );
        let v = core_versions();
        assert_eq!((v.proto_major, v.proto_minor), (PROTO_MAJOR, PROTO_MINOR));
        assert!(!v.core.is_empty());
    }
}
