//! The two metrics of SlopCodeBench (arXiv:2603.24755).
//!
//! ```text
//! mass(f)   = CC(f) * sqrt(SLOC(f))                        (Eq. 2)
//! Erosion   = sum{f : CC(f) > 10} mass(f) / sum{f} mass(f)  (Eq. 3)
//! Verbosity = |flagged lines UNION clone lines| / LOC       (Eq. 4)
//! ```
//!
//! Each function here is pure, so a test can compare it with a value that a person calculated.

use std::collections::BTreeSet;

use serde::Serialize;

use super::callables::Callable;

/// The limit of Radon for high complexity, and the limit of Eq. 3. It is not a setting.
pub(crate) const HIGH_COMPLEXITY: usize = 10;

/// One source line: the file and the line number, from 0.
pub(crate) type Line = (String, usize);

/// The metrics of one tree, with the counts behind them.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Metrics {
    /// Eq. 3.
    pub(crate) erosion: f64,
    /// Eq. 4.
    pub(crate) verbosity: f64,
    /// The measured files.
    pub(crate) files: usize,
    /// The callables that have a source line.
    pub(crate) callables: usize,
    /// The callables above the complexity limit.
    pub(crate) high_complexity_callables: usize,
    /// The mass of all callables.
    pub(crate) total_mass: f64,
    /// The mass of the callables above the limit.
    pub(crate) high_complexity_mass: f64,
    /// The source lines.
    pub(crate) loc: usize,
    /// The source lines that a slop rule flagged.
    pub(crate) flagged_lines: usize,
    /// The source lines in a copied block.
    pub(crate) clone_lines: usize,
    /// The lines that are flagged or copied. A line counts one time.
    pub(crate) union_lines: usize,
    /// The version of the slop rules.
    pub(crate) rule_pack_version: u32,
}

/// Eq. 2. The square root makes complexity more important than size.
pub(crate) fn mass(callable: &Callable) -> f64 {
    callable.complexity as f64 * (callable.sloc as f64).sqrt()
}

/// Tells if a callable is above the complexity limit. Erosion, the report and the ratchet use
/// this one rule. A callable with no source lines has no mass, so it does not count.
pub(crate) fn is_high_complexity(callable: &Callable) -> bool {
    callable.sloc > 0 && callable.complexity > HIGH_COMPLEXITY
}

/// Returns `part / whole`, or 0 for an empty tree.
fn share(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

impl Metrics {
    /// Calculates both metrics. The result does not contain the file count and the pack version.
    pub(crate) fn new(
        callables: &[Callable],
        flagged: &BTreeSet<Line>,
        clones: &BTreeSet<Line>,
        loc: usize,
    ) -> Metrics {
        let high = || callables.iter().filter(|c| is_high_complexity(c));
        // The sum of no floats is -0.0, and the report would print the sign.
        let total_mass = callables.iter().map(mass).sum::<f64>() + 0.0;
        let high_complexity_mass = high().map(mass).sum::<f64>() + 0.0;
        let union_lines = flagged.union(clones).count();
        Metrics {
            erosion: share(high_complexity_mass, total_mass),
            verbosity: share(union_lines as f64, loc as f64),
            callables: callables.iter().filter(|c| c.sloc > 0).count(),
            high_complexity_callables: high().count(),
            total_mass,
            high_complexity_mass,
            loc,
            flagged_lines: flagged.len(),
            clone_lines: clones.len(),
            union_lines,
            ..Metrics::default()
        }
    }
}
