//! The versioned runtime round pack: format, hash, loader and validator
//! (game.md §5 steps 4–5).
//!
//! The pack is loaded and validated here, in Rust, and exposed to Dart
//! through the bridge, so there is one parser. Identical inputs give
//! identical bytes.
//!
//! ```text
//! [b"SBPK"][format: u8][sha256 of body: 32 B][body: postcard(Pack)]
//! ```

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::pace::TICKS_PER_SECOND;
use crate::rounds::{Mechanic, ROUNDS, Symbol};

/// Schema version of [`Pack`].
pub const SCHEMA_VERSION: u32 = 1;
/// Container magic.
pub const MAGIC: [u8; 4] = *b"SBPK";
/// Container format version.
pub const FORMAT_VERSION: u8 = 1;
const HEADER_LEN: usize = 4 + 1 + 32;

/// An authored cue on the round's timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CueEvent {
    /// Tick of the cue.
    pub tick: u32,
    /// Cue name, resolved by the scene adapter.
    pub cue: String,
}

/// One sample of the unitless expression channel.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExpressionKey {
    /// Tick of the sample.
    pub tick: u32,
    /// Normalised value in `0..=1`.
    pub value: f32,
}

/// The reference duration of one judged segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaceSegment {
    /// Index of the symbol the segment starts after.
    pub from: u8,
    /// Index of the symbol it ends at (`from + 1`).
    pub to: u8,
    /// Reference duration in ticks.
    pub target_ticks: u32,
}

/// One round of the level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackRound {
    /// `r01`…`r10`.
    pub id: String,
    /// Animation clip, resolved against the rig contract.
    pub clip_id: String,
    /// Palette token or style.
    pub style_id: String,
    /// Abstract puzzle ID.
    pub puzzle_id: String,
    /// Localisation keys the round refers to.
    pub text_keys: Vec<String>,
    /// Expected symbols in order.
    pub symbols: Vec<Symbol>,
    /// Round length in ticks.
    pub duration_ticks: u32,
    /// Authored cue timings.
    pub cue_events: Vec<CueEvent>,
    /// The coarse expression channel, ticks strictly increasing.
    pub expression_keys: Vec<ExpressionKey>,
    /// One entry per judged segment.
    pub pace_segments: Vec<PaceSegment>,
}

/// The whole level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pack {
    /// [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Content identifier, stored with progress and replays.
    pub content_id: String,
    /// Tick rate; fixed at 60.
    pub ticks_per_second: u32,
    /// The ten rounds in level order.
    pub rounds: Vec<PackRound>,
}

/// One thing wrong with a pack.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IssueKind {
    /// Unsupported schema version.
    #[error("unsupported schema version {0}")]
    SchemaVersion(u32),
    /// The tick rate is not 60.
    #[error("ticks_per_second is {0}, expected 60")]
    TicksPerSecond(u32),
    /// An empty content ID.
    #[error("the content ID is empty")]
    EmptyContentId,
    /// The pack does not hold exactly ten rounds.
    #[error("the pack has {0} rounds, expected 10")]
    RoundCount(usize),
    /// A round of the level is missing.
    #[error("round {0} is missing")]
    MissingRound(String),
    /// A round ID appears twice.
    #[error("round {0} appears more than once")]
    DuplicateRound(String),
    /// A round ID outside `r01`…`r10`.
    #[error("unknown round {0}")]
    UnknownRound(String),
    /// Rounds are not in level order.
    #[error("rounds are not in level order")]
    WrongOrder,
    /// The symbols differ from the round table.
    #[error("the symbols differ from the level design")]
    Symbols,
    /// The number of pace segments differs from the judged segments.
    #[error("{found} pace segments, the round has {expected} judged segments")]
    PaceSegmentCount {
        /// Judged segments of the round.
        expected: usize,
        /// Segments found.
        found: usize,
    },
    /// A segment does not connect consecutive symbols.
    #[error("pace segment {0} does not connect consecutive symbols")]
    PaceSegmentLink(usize),
    /// A non-positive reference duration.
    #[error("pace segment {0} has a non-positive target")]
    NonPositiveTarget(usize),
    /// A round without duration.
    #[error("the round has no duration")]
    ZeroDuration,
    /// A cue beyond the end of the round.
    #[error("cue event at tick {0} is out of range")]
    CueOutOfRange(u32),
    /// Cues not in time order.
    #[error("cue events are not in time order")]
    CueOrder,
    /// An expression key beyond the end of the round.
    #[error("expression key at tick {0} is out of range")]
    KeyOutOfRange(u32),
    /// Expression ticks that do not increase.
    #[error("expression key ticks are not strictly increasing at {0}")]
    KeyOrder(u32),
    /// An expression value that is not finite or outside `0..=1`.
    #[error("expression value at tick {0} is not a finite number in 0..=1")]
    KeyValue(u32),
    /// A referenced asset or text key that does not resolve.
    #[error("key {0:?} does not resolve")]
    UnresolvedKey(String),
}

/// An issue with the round it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackIssue {
    /// The round, when the issue is specific to one.
    pub round: Option<String>,
    /// What is wrong.
    pub kind: IssueKind,
}

impl std::fmt::Display for PackIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.round {
            Some(r) => write!(f, "round {r}: {}", self.kind),
            None => write!(f, "{}", self.kind),
        }
    }
}

/// Why a pack could not be built, loaded or trusted.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PackError {
    /// Not a pack file.
    #[error("not a Shirotaru round pack")]
    BadMagic,
    /// A newer container format.
    #[error("unsupported pack format {0}")]
    UnsupportedFormat(u8),
    /// The file ends early.
    #[error("the pack is truncated")]
    Truncated,
    /// The stored hash does not match the body.
    #[error("the pack hash does not match its content")]
    HashMismatch,
    /// The body cannot be decoded.
    #[error("the pack body cannot be decoded: {0}")]
    Decode(String),
    /// The body cannot be encoded.
    #[error("the pack cannot be encoded: {0}")]
    Encode(String),
    /// The content breaks the rules of the level.
    #[error("the pack is invalid: {}", .0.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("; "))]
    Invalid(Vec<PackIssue>),
}

/// A decoded pack with its hash.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedPack {
    /// The content.
    pub pack: Pack,
    /// SHA-256 of the serialised body.
    pub hash: [u8; 32],
}

/// Lower-case hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// Serialises a pack into the container. The same pack always gives the
/// same bytes.
pub fn encode(pack: &Pack) -> Result<Vec<u8>, PackError> {
    let body = postcard::to_allocvec(pack).map_err(|e| PackError::Encode(e.to_string()))?;
    let mut out = Vec::with_capacity(HEADER_LEN + body.len());
    out.extend_from_slice(&MAGIC);
    out.push(FORMAT_VERSION);
    out.extend_from_slice(&sha256(&body));
    out.extend_from_slice(&body);
    Ok(out)
}

/// Reads the container and verifies the hash; does not check the content
/// rules, see [`validate`] and [`load`].
pub fn decode(bytes: &[u8]) -> Result<LoadedPack, PackError> {
    if bytes.len() < 4 || bytes[..4] != MAGIC {
        return Err(PackError::BadMagic);
    }
    if bytes.len() < HEADER_LEN {
        return Err(PackError::Truncated);
    }
    if bytes[4] != FORMAT_VERSION {
        return Err(PackError::UnsupportedFormat(bytes[4]));
    }
    let body = &bytes[HEADER_LEN..];
    let hash = sha256(body);
    if hash != bytes[5..HEADER_LEN] {
        return Err(PackError::HashMismatch);
    }
    let pack = postcard::from_bytes(body).map_err(|e| PackError::Decode(e.to_string()))?;
    Ok(LoadedPack { pack, hash })
}

/// Decodes, verifies the hash and validates the content.
pub fn load(bytes: &[u8], resolves: &dyn Fn(&str) -> bool) -> Result<LoadedPack, PackError> {
    let loaded = decode(bytes)?;
    let issues = validate(&loaded.pack, resolves);
    if issues.is_empty() {
        Ok(loaded)
    } else {
        Err(PackError::Invalid(issues))
    }
}

/// Checks every rule of game.md §5 step 5 and returns all issues found.
///
/// `resolves` answers whether an asset or text key exists.
pub fn validate(pack: &Pack, resolves: &dyn Fn(&str) -> bool) -> Vec<PackIssue> {
    let mut issues = Vec::new();
    let mut add = |round: Option<&str>, kind: IssueKind| {
        issues.push(PackIssue {
            round: round.map(str::to_string),
            kind,
        });
    };
    if pack.schema_version != SCHEMA_VERSION {
        add(None, IssueKind::SchemaVersion(pack.schema_version));
    }
    if pack.ticks_per_second != TICKS_PER_SECOND {
        add(None, IssueKind::TicksPerSecond(pack.ticks_per_second));
    }
    if pack.content_id.is_empty() {
        add(None, IssueKind::EmptyContentId);
    }
    if pack.rounds.len() != ROUNDS.len() {
        add(None, IssueKind::RoundCount(pack.rounds.len()));
    }
    for spec in &ROUNDS {
        match pack.rounds.iter().filter(|r| r.id == spec.id).count() {
            0 => add(None, IssueKind::MissingRound(spec.id.to_string())),
            1 => {}
            _ => add(None, IssueKind::DuplicateRound(spec.id.to_string())),
        }
    }
    for r in &pack.rounds {
        if !ROUNDS.iter().any(|s| s.id == r.id) {
            add(None, IssueKind::UnknownRound(r.id.clone()));
        }
    }
    let order: Vec<&str> = pack.rounds.iter().map(|r| r.id.as_str()).collect();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    if order != sorted {
        add(None, IssueKind::WrongOrder);
    }

    for r in &pack.rounds {
        let id = Some(r.id.as_str());
        if let Some(spec) = ROUNDS.iter().find(|s| s.id == r.id) {
            let symbols_ok = if spec.mechanic == Mechanic::Choice {
                r.symbols.len() == 1
            } else {
                r.symbols == spec.symbols
            };
            if !symbols_ok {
                add(id, IssueKind::Symbols);
            }
            let expected = spec.judged_segments;
            if r.pace_segments.len() != expected {
                add(
                    id,
                    IssueKind::PaceSegmentCount {
                        expected,
                        found: r.pace_segments.len(),
                    },
                );
            }
        }
        for (i, s) in r.pace_segments.iter().enumerate() {
            if usize::from(s.from) != i
                || usize::from(s.to) != i + 1
                || usize::from(s.to) >= r.symbols.len()
            {
                add(id, IssueKind::PaceSegmentLink(i));
            }
            if s.target_ticks == 0 {
                add(id, IssueKind::NonPositiveTarget(i));
            }
        }
        if r.duration_ticks == 0 {
            add(id, IssueKind::ZeroDuration);
        }
        let mut last_cue = 0;
        for c in &r.cue_events {
            if c.tick > r.duration_ticks {
                add(id, IssueKind::CueOutOfRange(c.tick));
            }
            if c.tick < last_cue {
                add(id, IssueKind::CueOrder);
            }
            last_cue = c.tick;
            if !resolves(&c.cue) {
                add(id, IssueKind::UnresolvedKey(c.cue.clone()));
            }
        }
        let mut last_key: Option<u32> = None;
        for k in &r.expression_keys {
            if k.tick > r.duration_ticks {
                add(id, IssueKind::KeyOutOfRange(k.tick));
            }
            if last_key.is_some_and(|l| k.tick <= l) {
                add(id, IssueKind::KeyOrder(k.tick));
            }
            last_key = Some(k.tick);
            if !k.value.is_finite() || !(0.0..=1.0).contains(&k.value) {
                add(id, IssueKind::KeyValue(k.tick));
            }
        }
        for key in std::iter::once(&r.clip_id)
            .chain(std::iter::once(&r.style_id))
            .chain(&r.text_keys)
        {
            if !resolves(key) {
                add(id, IssueKind::UnresolvedKey(key.clone()));
            }
        }
    }
    issues
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::rounds::ROUNDS;

    /// A valid pack: ten rounds with plausible content.
    pub fn sample_pack() -> Pack {
        Pack {
            schema_version: SCHEMA_VERSION,
            content_id: "level1-test".into(),
            ticks_per_second: TICKS_PER_SECOND,
            rounds: ROUNDS
                .iter()
                .map(|s| PackRound {
                    id: s.id.into(),
                    clip_id: format!("cue_{}", s.id),
                    style_id: "ink".into(),
                    puzzle_id: format!("puzzle_{}", s.id),
                    text_keys: vec![format!("round.{}.title", s.id)],
                    symbols: s.symbols.to_vec(),
                    duration_ticks: 600,
                    cue_events: vec![
                        CueEvent {
                            tick: 60,
                            cue: "glow".into(),
                        },
                        CueEvent {
                            tick: 300,
                            cue: "glow".into(),
                        },
                    ],
                    expression_keys: (0..=10)
                        .map(|k| ExpressionKey {
                            tick: k * 60,
                            value: k as f32 / 10.0,
                        })
                        .collect(),
                    pace_segments: (0..s.judged_segments)
                        .map(|i| PaceSegment {
                            from: i as u8,
                            to: i as u8 + 1,
                            target_ticks: 45 + i as u32,
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    pub fn all_keys(_: &str) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    fn issues(p: &Pack) -> Vec<IssueKind> {
        validate(p, &all_keys).into_iter().map(|i| i.kind).collect()
    }

    #[test]
    fn a_valid_pack_encodes_deterministically_and_loads() {
        let pack = sample_pack();
        let a = encode(&pack).unwrap();
        let b = encode(&pack).unwrap();
        assert_eq!(a, b);
        assert!(a.starts_with(b"SBPK\x01"));
        let loaded = load(&a, &all_keys).unwrap();
        assert_eq!(loaded.pack, pack);
        assert_eq!(loaded.hash, sha256(&a[HEADER_LEN..]));
        assert_eq!(hex(&loaded.hash).len(), 64);
        assert!(issues(&pack).is_empty());
    }

    #[test]
    fn the_container_is_checked() {
        let bytes = encode(&sample_pack()).unwrap();
        assert_eq!(decode(b"").unwrap_err(), PackError::BadMagic);
        assert_eq!(
            decode(b"XXXXXXXXXXXXXXXX").unwrap_err(),
            PackError::BadMagic
        );
        assert_eq!(decode(&bytes[..20]).unwrap_err(), PackError::Truncated);
        let mut future = bytes.clone();
        future[4] = 9;
        assert_eq!(
            decode(&future).unwrap_err(),
            PackError::UnsupportedFormat(9)
        );
        let mut flipped = bytes.clone();
        let last = flipped.len() - 1;
        flipped[last] ^= 1;
        assert_eq!(decode(&flipped).unwrap_err(), PackError::HashMismatch);
        // A body that hashes correctly but is not a pack.
        let body = [0xFFu8; 5];
        let mut junk = Vec::new();
        junk.extend_from_slice(&MAGIC);
        junk.push(FORMAT_VERSION);
        junk.extend_from_slice(&sha256(&body));
        junk.extend_from_slice(&body);
        assert!(matches!(decode(&junk).unwrap_err(), PackError::Decode(_)));
        for e in [
            PackError::BadMagic,
            PackError::Truncated,
            PackError::HashMismatch,
            PackError::Encode("x".into()),
        ] {
            assert!(!e.to_string().is_empty());
        }
    }

    #[test]
    fn structural_rules_are_enforced() {
        let mut p = sample_pack();
        p.schema_version = 2;
        p.ticks_per_second = 30;
        p.content_id.clear();
        let k = issues(&p);
        assert!(k.contains(&IssueKind::SchemaVersion(2)));
        assert!(k.contains(&IssueKind::TicksPerSecond(30)));
        assert!(k.contains(&IssueKind::EmptyContentId));

        let mut p = sample_pack();
        p.rounds.remove(3);
        let k = issues(&p);
        assert!(k.contains(&IssueKind::RoundCount(9)));
        assert!(k.contains(&IssueKind::MissingRound("r04".into())));

        let mut p = sample_pack();
        p.rounds[4] = p.rounds[3].clone();
        let k = issues(&p);
        assert!(k.contains(&IssueKind::DuplicateRound("r04".into())));
        assert!(k.contains(&IssueKind::MissingRound("r05".into())));

        let mut p = sample_pack();
        p.rounds[9].id = "r11".into();
        let k = issues(&p);
        assert!(k.contains(&IssueKind::UnknownRound("r11".into())));
        assert!(k.contains(&IssueKind::MissingRound("r10".into())));

        let mut p = sample_pack();
        p.rounds.swap(0, 1);
        assert!(issues(&p).contains(&IssueKind::WrongOrder));
    }

    #[test]
    fn round_rules_are_enforced() {
        let mut p = sample_pack();
        p.rounds[3].symbols = vec![Symbol::Circle, Symbol::Bar];
        p.rounds[9].pace_segments.pop();
        p.rounds[0].pace_segments.push(PaceSegment {
            from: 0,
            to: 1,
            target_ticks: 10,
        });
        let k = issues(&p);
        assert!(k.contains(&IssueKind::Symbols));
        assert!(k.contains(&IssueKind::PaceSegmentCount {
            expected: 3,
            found: 2
        }));
        assert!(k.contains(&IssueKind::PaceSegmentCount {
            expected: 0,
            found: 1
        }));

        let mut p = sample_pack();
        p.rounds[3].pace_segments[0].target_ticks = 0;
        p.rounds[7].pace_segments[1].from = 0;
        let k = issues(&p);
        assert!(k.contains(&IssueKind::NonPositiveTarget(0)));
        assert!(k.contains(&IssueKind::PaceSegmentLink(1)));

        let mut p = sample_pack();
        p.rounds[2].duration_ticks = 0;
        assert!(issues(&p).contains(&IssueKind::ZeroDuration));
    }

    #[test]
    fn the_choice_round_accepts_any_single_symbol() {
        let mut p = sample_pack();
        p.rounds[6].symbols = vec![Symbol::Bar];
        assert!(issues(&p).is_empty());
        p.rounds[6].symbols = vec![Symbol::Bar, Symbol::Circle];
        assert!(issues(&p).contains(&IssueKind::Symbols));
    }

    #[test]
    fn events_and_keys_must_be_in_range_and_in_order() {
        let mut p = sample_pack();
        let r = &mut p.rounds[1];
        r.cue_events = vec![
            CueEvent {
                tick: 700,
                cue: "a".into(),
            },
            CueEvent {
                tick: 100,
                cue: "b".into(),
            },
        ];
        r.expression_keys = vec![
            ExpressionKey {
                tick: 10,
                value: 0.5,
            },
            ExpressionKey {
                tick: 10,
                value: 0.5,
            },
            ExpressionKey {
                tick: 20,
                value: f32::NAN,
            },
            ExpressionKey {
                tick: 30,
                value: 1.5,
            },
            ExpressionKey {
                tick: 40,
                value: -0.1,
            },
            ExpressionKey {
                tick: 601,
                value: 0.2,
            },
        ];
        let k = issues(&p);
        assert!(k.contains(&IssueKind::CueOutOfRange(700)));
        assert!(k.contains(&IssueKind::CueOrder));
        assert!(k.contains(&IssueKind::KeyOrder(10)));
        assert!(k.contains(&IssueKind::KeyValue(20)));
        assert!(k.contains(&IssueKind::KeyValue(30)));
        assert!(k.contains(&IssueKind::KeyValue(40)));
        assert!(k.contains(&IssueKind::KeyOutOfRange(601)));
    }

    #[test]
    fn unresolved_keys_are_reported_per_round() {
        let p = sample_pack();
        let known = |k: &str| k != "round.r05.title" && k != "cue_r02" && k != "glow";
        let issues = validate(&p, &known);
        let keys: Vec<(&str, &IssueKind)> = issues
            .iter()
            .map(|i| (i.round.as_deref().unwrap(), &i.kind))
            .collect();
        assert!(keys.contains(&("r05", &IssueKind::UnresolvedKey("round.r05.title".into()))));
        assert!(keys.contains(&("r02", &IssueKind::UnresolvedKey("cue_r02".into()))));
        assert!(keys.contains(&("r01", &IssueKind::UnresolvedKey("glow".into()))));
        let text = issues[0].to_string();
        assert!(text.starts_with("round r0"), "{text}");
        let err = load(&encode(&p).unwrap(), &known).unwrap_err();
        assert!(matches!(&err, PackError::Invalid(v) if !v.is_empty()));
        assert!(err.to_string().contains("does not resolve"));
        let global = PackIssue {
            round: None,
            kind: IssueKind::WrongOrder,
        };
        assert_eq!(global.to_string(), "rounds are not in level order");
    }
}
