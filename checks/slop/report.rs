//! The text report of the slop gate.

use std::cmp::Ordering;

use super::config::Config;
use super::gate::{AGENT, HUMAN, each};
use super::measure::Measurement;
use super::metrics::{HIGH_COMPLEXITY, Metrics, is_high_complexity, mass};

/// The number of complex callables that the report shows.
const TOP: usize = 10;

/// Returns the change of each metric against the merge base.
fn delta_lines(head: &Metrics, base: &Metrics, config: &Config) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        "  Change against the merge base:".to_string(),
    ];
    let before = [base.erosion, base.verbosity];
    for ((name, value, limit), before) in each(head, config.max_delta).into_iter().zip(before) {
        let delta = value - before;
        let verdict = match limit {
            None => "no limit".to_string(),
            Some(limit) if delta > limit => format!("OVER the {limit} limit"),
            Some(limit) => format!("within the {limit} limit"),
        };
        lines.push(format!(
            "    {name:<10} {before:.4} -> {value:.4}  {delta:+.4}  ({verdict})"
        ));
    }
    lines.push(format!(
        "  A median human commit moves them +{} and +{}. An agent checkpoint moves them +{} and +{}.",
        HUMAN[0], HUMAN[1], AGENT[0], AGENT[1]
    ));
    lines
}

/// Returns the callables with the most complexity mass: look there first when erosion fails.
fn offender_lines(head: &Measurement) -> Vec<String> {
    let mut offenders: Vec<_> = head
        .callables
        .iter()
        .filter(|callable| is_high_complexity(callable))
        .collect();
    if offenders.is_empty() {
        return Vec::new();
    }
    offenders.sort_by(|a, b| mass(b).partial_cmp(&mass(a)).unwrap_or(Ordering::Equal));
    let mut lines = vec![String::new(), "  Highest complexity mass:".to_string()];
    lines.extend(offenders.iter().take(TOP).map(|callable| {
        format!(
            "    {}:{}  CC {}, {} SLOC, mass {:.0}",
            callable.file,
            callable.start_line + 1,
            callable.complexity,
            callable.sloc,
            mass(callable)
        )
    }));
    lines
}

/// Returns the report: the metrics, the change and the most complex callables.
pub(crate) fn format(head: &Measurement, base: Option<&Metrics>, config: &Config) -> String {
    let metrics = &head.metrics;
    let mut lines = vec![
        "Code degradation metrics, SlopCodeBench (arXiv:2603.24755)".to_string(),
        String::new(),
        format!(
            "  Erosion    {:.4}  ({}/{} callables over CC {HIGH_COMPLEXITY}, {:.0}/{:.0} mass)",
            metrics.erosion,
            metrics.high_complexity_callables,
            metrics.callables,
            metrics.high_complexity_mass,
            metrics.total_mass
        ),
        format!(
            "  Verbosity  {:.4}  ({}/{} source lines: {} flagged, {} copied)",
            metrics.verbosity,
            metrics.union_lines,
            metrics.loc,
            metrics.flagged_lines,
            metrics.clone_lines
        ),
        format!(
            "  {} files, rule pack v{}",
            metrics.files, metrics.rule_pack_version
        ),
    ];
    if let Some(base) = base {
        lines.extend(delta_lines(metrics, base, config));
    }
    lines.extend(offender_lines(head));
    lines.join("\n")
}
