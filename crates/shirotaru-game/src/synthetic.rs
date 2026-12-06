//! Standing synthetic clip library (game.md §5.1): valid, non-identifying CSV
//! fixtures covering every mechanic, with known segment durations, so
//! engineering is never blocked on approved takes. Synthetic rounds are
//! tagged, never shipped and excluded from the reviewer queue.

use std::collections::HashMap;

use shirotaru_fusion::calib::Calibration;
use shirotaru_fusion::csvfmt::to_csv_string;
use shirotaru_fusion::exchange::SessionMeta;
use shirotaru_fusion::synth::{SimConfig, Trajectory, simulate, with_session_zero};
use shirotaru_fusion::tracker::{ElevationFrame, EndElevation};

use crate::compile::{Manifest, ManifestRound, Review, ReviewStatus, TakeRef, analyse_events};
use crate::pack::{CueEvent, hex, sha256};
use crate::rounds::{ROUNDS, Symbol};
use crate::selector::{SelectorConfig, StickInput};

/// Elevation of a symbol's band centre, degrees.
pub const fn symbol_elevation(symbol: Symbol) -> f64 {
    match symbol {
        Symbol::Circle => 20.0,
        Symbol::Diamond => 0.0,
        Symbol::Bar => -20.0,
    }
}

/// How long each symbol is held in a defender take, seconds.
pub const HOLD_S: f64 = 0.9;
/// Level, still lead-in of a defender take, seconds.
pub const LEAD_IN_S: f64 = 1.0;

/// A take as files.
#[derive(Debug, Clone, PartialEq)]
pub struct TakeFiles {
    /// CSV v2 bytes.
    pub csv: Vec<u8>,
    /// Matching `…_meta.json`.
    pub meta: String,
}

/// Time the excursion before a leading `Diamond` takes each way, seconds.
/// Resting at neutral is not an entry, so a take whose first symbol is
/// `Diamond` must leave level and return. Both ways are quick enough that
/// the stick spends less than the hold time in the outer band.
pub const EXCURSION_S: f64 = 0.3;
/// Elevation reached by that excursion, degrees: just past the entry
/// threshold, so the stick is in the outer band only briefly.
pub const EXCURSION_DEG: f64 = 12.5;

/// Elevation knots of a defender take: level lead-in, then for each symbol a
/// move of `move_s[i]` seconds followed by a hold. A leading `Diamond` is
/// reached by a quick excursion instead (`move_s[0]` is not used).
pub fn defender_knots(symbols: &[Symbol], move_s: &[f64]) -> Vec<(f64, f64)> {
    let mut knots = vec![(0.0, 0.0), (LEAD_IN_S, 0.0)];
    let (mut t, mut at) = (LEAD_IN_S, 0.0);
    for (i, (symbol, m)) in symbols.iter().zip(move_s).enumerate() {
        let target = symbol_elevation(*symbol);
        if i == 0 && *symbol == Symbol::Diamond {
            knots.push((t + EXCURSION_S, EXCURSION_DEG));
            knots.push((t + 2.0 * EXCURSION_S, target));
            knots.push((t + 2.0 * EXCURSION_S + HOLD_S, target));
            t += 2.0 * EXCURSION_S + HOLD_S;
        } else {
            knots.push((t + m, target));
            knots.push((t + m + HOLD_S, target));
            t += m + HOLD_S;
        }
        at = target;
    }
    knots.push((t + 0.5, at));
    knots
}
/// The eased elevation at time `t` along `knots`.
pub fn profile_at(knots: &[(f64, f64)], t: f64) -> f64 {
    let Some(&(t0, v0)) = knots.first() else {
        return 0.0;
    };
    if t <= t0 {
        return v0;
    }
    for pair in knots.windows(2) {
        let ((ta, va), (tb, vb)) = (pair[0], pair[1]);
        if t <= tb {
            let u = ((t - ta) / (tb - ta)).clamp(0.0, 1.0);
            return va + (vb - va) * u * u * (3.0 - 2.0 * u);
        }
    }
    knots.last().map_or(v0, |k| k.1)
}

fn meta_for(session_id: String) -> SessionMeta {
    let mut m = SessionMeta::new(
        session_id,
        "2026-12-01T10:00:00+02:00",
        Calibration::standard(),
    );
    m.name = "synthetic fixture".into();
    m.app_version = "synthetic".into();
    m
}

fn files_from(traj: &Trajectory, seconds: f64, seed: u64) -> TakeFiles {
    let cal = Calibration::standard();
    let data =
        with_session_zero(simulate(traj, &SimConfig::realistic(seconds, seed)).to_session(&cal));
    let csv = to_csv_string(&data).unwrap_or_default().into_bytes();
    let id = format!("00000000-0000-4000-8000-{:012x}", seed);
    TakeFiles {
        csv,
        meta: meta_for(id).to_json(),
    }
}

/// A defender take that performs `symbols` with the given move times.
pub fn defender_take(symbols: &[Symbol], move_s: &[f64], seed: u64) -> TakeFiles {
    let knots = defender_knots(symbols, move_s);
    let total = knots.last().map_or(1.0, |k| k.0) + 0.3;
    let traj = Trajectory::elevation_profile(knots);
    files_from(&traj, total, seed)
}

/// An opponent cue take: a gentle gesture with varying speed.
pub fn opponent_take(seconds: f64, seed: u64) -> TakeFiles {
    let traj = Trajectory::euler(|t| {
        (
            0.35 * (1.3 * t).sin(),
            0.45 * (0.9 * t + 1.0).sin() * (1.0 + 0.5 * (0.4 * t).sin()),
            0.6 * (0.7 * t).sin(),
        )
    });
    files_from(&traj, seconds, seed)
}

/// A take with no movement, for the negative fixtures.
pub fn still_take(seconds: f64, seed: u64) -> TakeFiles {
    files_from(
        &Trajectory::still(shirotaru_fusion::units::Quat::identity()),
        seconds,
        seed,
    )
}

/// Move times of the fixture round with 0-based index `round`: the first
/// move leaves neutral, the others set the segment durations.
pub fn move_times(round: usize) -> Vec<f64> {
    let n = ROUNDS[round].symbols.len();
    (0..n)
        .map(|k| {
            if k == 0 {
                1.0
            } else {
                0.8 + 0.2 * ((round + k) % 4) as f64
            }
        })
        .collect()
}

/// Segment durations the selector yields on the exact, noise-free profile.
pub fn expected_segments(symbols: &[Symbol], move_s: &[f64]) -> Vec<f64> {
    let knots = defender_knots(symbols, move_s);
    let mut input = StickInput::new(SelectorConfig::default());
    input.set_neutral([0.0, 0.0]);
    input.arm();
    let total_ms = (knots.last().map_or(0.0, |k| k.0) * 1000.0) as i64;
    let mut events = Vec::new();
    for ms in 0..total_ms {
        let e = Some(EndElevation {
            deg: profile_at(&knots, ms as f64 / 1000.0),
            clipped: false,
            degraded: false,
        });
        events.extend(input.push(&ElevationFrame {
            t_us: ms * 1000,
            ends: [e, e],
        }));
    }
    analyse_events(symbols, &events).unwrap_or_default()
}

/// A complete synthetic level: the manifest and every file it refers to.
pub fn fixture_manifest(seed: u64) -> (Manifest, HashMap<String, Vec<u8>>) {
    let mut files = HashMap::new();
    let mut rounds = Vec::new();
    for (i, spec) in ROUNDS.iter().enumerate() {
        let opp = opponent_take(6.0 + (i % 3) as f64, seed * 1000 + 2 * i as u64);
        let def = defender_take(spec.symbols, &move_times(i), seed * 1000 + 2 * i as u64 + 1);
        let mut take = |kind: &str, files_of: TakeFiles| {
            let csv = format!("{kind}_{}.csv", spec.id);
            let meta = format!("{kind}_{}_meta.json", spec.id);
            let sha = hex(&sha256(&files_of.csv));
            files.insert(csv.clone(), files_of.csv);
            files.insert(meta.clone(), files_of.meta.into_bytes());
            TakeRef {
                csv,
                meta: Some(meta),
                sha256: sha,
                trim_us: None,
            }
        };
        let opponent = take("opponent", opp);
        let defender = take("defender", def);
        rounds.push(ManifestRound {
            id: spec.id.into(),
            clip_id: format!("cue_{}", spec.id),
            style_id: "ink".into(),
            puzzle_id: format!("puzzle_{}", spec.id),
            text_keys: vec![format!("round.{}.title", spec.id)],
            cue_events: vec![
                CueEvent {
                    tick: 60,
                    cue: "glow".into(),
                },
                CueEvent {
                    tick: 240,
                    cue: "accent".into(),
                },
            ],
            duration_ticks: 600,
            symbols: None,
            opponent,
            defender,
            review: Review {
                status: ReviewStatus::Pending,
                approved_by: Vec::new(),
                rights_cleared: false,
            },
            synthetic: true,
        });
    }
    let manifest = Manifest {
        content_id: format!("synthetic-{seed}"),
        hold_ms: 400,
        reviewers: Vec::new(),
        rounds,
    };
    (manifest, files)
}

/// Every key the synthetic manifest refers to, one per line (for
/// `--known-keys`).
pub fn fixture_keys() -> String {
    let mut keys = vec!["ink".to_string(), "glow".to_string(), "accent".to_string()];
    for spec in &ROUNDS {
        keys.push(format!("cue_{}", spec.id));
        keys.push(format!("round.{}.title", spec.id));
    }
    keys.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knots_describe_lead_in_moves_and_holds() {
        let k = defender_knots(&[Symbol::Bar, Symbol::Circle], &[1.0, 2.0]);
        assert_eq!(k[0], (0.0, 0.0));
        assert_eq!(k[1], (1.0, 0.0));
        assert_eq!(k[2], (2.0, -20.0));
        assert_eq!(k[3], (2.9, -20.0));
        assert_eq!(k[4], (4.9, 20.0));
        assert_eq!(*k.last().unwrap(), (5.8 + 0.5, 20.0));
        // A leading Diamond is reached by an excursion.
        let d = defender_knots(&[Symbol::Diamond], &[9.0]);
        assert_eq!(d[2], (1.3, 12.5));
        assert_eq!(d[3], (1.6, 0.0));
        assert_eq!(profile_at(&k, -1.0), 0.0);
        assert_eq!(profile_at(&k, 1.5), -10.0);
        assert_eq!(profile_at(&k, 100.0), 20.0);
        assert_eq!(profile_at(&[], 1.0), 0.0);
        assert_eq!(symbol_elevation(Symbol::Diamond), 0.0);
    }

    #[test]
    fn expected_segments_grow_with_the_move_time() {
        let fast = expected_segments(&[Symbol::Bar, Symbol::Circle], &[1.0, 0.8]);
        let slow = expected_segments(&[Symbol::Bar, Symbol::Circle], &[1.0, 1.4]);
        assert_eq!((fast.len(), slow.len()), (1, 1));
        assert!(slow[0] > fast[0] * 1.5, "{fast:?} {slow:?}");
    }

    #[test]
    fn fixtures_are_reproducible_and_complete() {
        let (a, files_a) = fixture_manifest(1);
        let (b, files_b) = fixture_manifest(1);
        assert_eq!(a, b);
        assert_eq!(files_a, files_b);
        assert_eq!(files_a.len(), 40);
        assert!(a.rounds.iter().all(|r| r.synthetic));
        assert_ne!(fixture_manifest(2).1, files_a);
        assert!(fixture_keys().contains("round.r10.title"));
        assert_eq!(move_times(9).len(), 4);
        let csv = String::from_utf8(files_a["opponent_r01.csv"].clone()).unwrap();
        assert!(csv.starts_with("t_us,end,"));
        assert!(csv.contains("session_zero"));
    }
}
