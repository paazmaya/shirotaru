//! The ten rounds of level 1 (game.md §2 table).

use serde::{Deserialize, Serialize};

/// The three selector states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Symbol {
    /// Front tip raised.
    Circle,
    /// Front tip level.
    Diamond,
    /// Front tip lowered.
    Bar,
}

impl Symbol {
    /// All symbols.
    pub const ALL: [Symbol; 3] = [Symbol::Circle, Symbol::Diamond, Symbol::Bar];

    /// Lower-case name used in manifests and reports.
    pub const fn name(self) -> &'static str {
        match self {
            Symbol::Circle => "circle",
            Symbol::Diamond => "diamond",
            Symbol::Bar => "bar",
        }
    }
}

/// How a round is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mechanic {
    /// One symbol.
    Single,
    /// Several symbols in order, with pace judged between them.
    Sequence,
    /// Pick the labelled symbol from two displayed choices.
    Choice,
}

/// One row of the round table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundSpec {
    /// Stable ID, `r01`…`r10`.
    pub id: &'static str,
    /// Working title.
    pub title: &'static str,
    /// Mechanic.
    pub mechanic: Mechanic,
    /// The expected symbols in order. For a [`Mechanic::Choice`] round the
    /// symbol is set by the puzzle, so this is only the default.
    pub symbols: &'static [Symbol],
    /// Judged pace segments: `symbols.len() − 1` for sequences, else 0.
    pub judged_segments: usize,
}

use Symbol::{Bar, Circle, Diamond};

/// The ten rounds in level order.
pub const ROUNDS: [RoundSpec; 10] = [
    RoundSpec {
        id: "r01",
        title: "First Light",
        mechanic: Mechanic::Single,
        symbols: &[Bar],
        judged_segments: 0,
    },
    RoundSpec {
        id: "r02",
        title: "Orbit",
        mechanic: Mechanic::Single,
        symbols: &[Circle],
        judged_segments: 0,
    },
    RoundSpec {
        id: "r03",
        title: "Facet",
        mechanic: Mechanic::Single,
        symbols: &[Diamond],
        judged_segments: 0,
    },
    RoundSpec {
        id: "r04",
        title: "Two Notes",
        mechanic: Mechanic::Sequence,
        symbols: &[Bar, Circle],
        judged_segments: 1,
    },
    RoundSpec {
        id: "r05",
        title: "Echo",
        mechanic: Mechanic::Sequence,
        symbols: &[Diamond, Bar],
        judged_segments: 1,
    },
    RoundSpec {
        id: "r06",
        title: "Return",
        mechanic: Mechanic::Sequence,
        symbols: &[Circle, Bar],
        judged_segments: 1,
    },
    RoundSpec {
        id: "r07",
        title: "Lantern",
        mechanic: Mechanic::Choice,
        symbols: &[Circle],
        judged_segments: 0,
    },
    RoundSpec {
        id: "r08",
        title: "Pattern",
        mechanic: Mechanic::Sequence,
        symbols: &[Diamond, Bar, Circle],
        judged_segments: 2,
    },
    RoundSpec {
        id: "r09",
        title: "Encore",
        mechanic: Mechanic::Sequence,
        symbols: &[Circle, Bar, Diamond],
        judged_segments: 2,
    },
    RoundSpec {
        id: "r10",
        title: "Finale",
        mechanic: Mechanic::Sequence,
        symbols: &[Bar, Circle, Bar, Diamond],
        judged_segments: 3,
    },
];

/// The spec of a round by ID.
pub fn round_spec(id: &str) -> Option<&'static RoundSpec> {
    ROUNDS.iter().find(|r| r.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_matches_the_design_document() {
        assert_eq!(ROUNDS.len(), 10);
        for (i, r) in ROUNDS.iter().enumerate() {
            assert_eq!(r.id, format!("r{:02}", i + 1));
            let expected = if r.mechanic == Mechanic::Sequence {
                r.symbols.len() - 1
            } else {
                0
            };
            assert_eq!(r.judged_segments, expected, "{}", r.id);
            assert!(!r.symbols.is_empty());
        }
        assert_eq!(ROUNDS.iter().map(|r| r.judged_segments).sum::<usize>(), 10);
        assert_eq!(
            round_spec("r10").unwrap().symbols,
            &[Bar, Circle, Bar, Diamond]
        );
        assert_eq!(round_spec("r07").unwrap().mechanic, Mechanic::Choice);
        assert!(round_spec("r11").is_none());
    }

    #[test]
    fn symbols_have_stable_names() {
        let names: Vec<_> = Symbol::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(names, ["circle", "diamond", "bar"]);
    }
}
