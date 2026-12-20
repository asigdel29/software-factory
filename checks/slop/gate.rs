//! The verdict: which checks a measured change fails.
//!
//! It is pure. It takes the measurements and the config, and returns the messages.

use std::path::Path;

use super::callables::WAIVER;
use super::config::{Config, Limits};
use super::hot::HotCallable;
use super::metrics::{HIGH_COMPLEXITY, Metrics};

/// The median change of a human commit, from section 3.3 of the paper: erosion and verbosity.
/// It is the recommended `maxDelta`.
pub(crate) const HUMAN: [f64; 2] = [0.0053, 0.0022];

/// The change of one agent checkpoint, from section 3.3 of the paper: erosion and verbosity.
pub(crate) const AGENT: [f64; 2] = [0.0264, 0.0144];

/// All that the verdict depends on.
pub(crate) struct Input<'a> {
    /// The config of the repository.
    pub(crate) config: &'a Config,
    /// The path of the config, so a message can name the file.
    pub(crate) config_path: &'a Path,
    /// The metrics of the tree under test.
    pub(crate) head: &'a Metrics,
    /// The metrics of the merge base, when there is a base.
    pub(crate) base: Option<&'a Metrics>,
    /// The callables that break the ratchet.
    pub(crate) hot: &'a [HotCallable],
}

/// Returns the name, the value and the limit of each metric, in the order of the report.
pub(crate) fn each(metrics: &Metrics, limits: Limits) -> [(&'static str, f64, Option<f64>); 2] {
    [
        ("erosion", metrics.erosion, limits.erosion),
        ("verbosity", metrics.verbosity, limits.verbosity),
    ]
}

/// Returns the failure that makes each later number meaningless: limits from an older rule pack,
/// or a limit for one change with no base. A gate that skips its rule looks like a pass.
fn stop(input: &Input) -> Option<String> {
    let Config {
        thresholds,
        max_delta,
        ..
    } = input.config;
    let calibrated = input.config.calibrated_at_rule_pack_version;
    let current = input.head.rule_pack_version;
    let has = |limits: &Limits| limits.erosion.is_some() || limits.verbosity.is_some();
    if has(thresholds) && calibrated != current {
        return Some(format!(
            "::error::the rule pack is v{current}, but the thresholds in {} are from \
             v{calibrated}. Run with --report, then write the new thresholds and \
             calibratedAtRulePackVersion in one commit.",
            input.config_path.display()
        ));
    }
    if input.base.is_none() && (has(max_delta) || input.config.hot_callables) {
        return Some(
            "::error::--base was not given, so the change was never measured. Give the base of \
             the pull request, or set maxDelta to null and hotCallables to false."
                .to_string(),
        );
    }
    None
}

/// Returns one failure for each metric that the change moved past its limit.
fn delta_failures(input: &Input, base: &Metrics) -> Vec<String> {
    let advice = [
        "Move the new branches into their own function.",
        "Remove the duplicated lines.",
    ];
    let before = [base.erosion, base.verbosity];
    let mut failures = Vec::new();
    for (index, (name, value, limit)) in each(input.head, input.config.max_delta)
        .into_iter()
        .enumerate()
    {
        let delta = value - before[index];
        if let Some(limit) = limit.filter(|limit| delta > *limit) {
            let rate = delta / HUMAN[index];
            failures.push(format!(
                "::error::{name} rose {delta:+.4} ({:.4} -> {value:.4}), past the {limit} allowed \
                 for one change. That is {rate:.1}x the median human commit. {}",
                before[index], advice[index]
            ));
        }
    }
    failures
}

/// Returns one failure for each metric above its absolute limit.
fn threshold_failures(input: &Input) -> Vec<String> {
    each(input.head, input.config.thresholds)
        .into_iter()
        .filter_map(|(name, value, limit)| {
            let limit = limit.filter(|limit| value > *limit)?;
            Some(format!(
                "::error::{name} {value:.4} exceeds the threshold {limit}. Do not raise the \
                 threshold. Remove branches from the largest functions, or duplicated lines."
            ))
        })
        .collect()
}

/// Returns the failure of one callable, as an annotation on its line.
fn hot_failure(hot: &HotCallable) -> String {
    let name = hot.name.as_deref().unwrap_or("this callable");
    let complexity = hot.complexity;
    let what = match hot.base_complexity {
        None => format!("is new at CC {complexity}"),
        Some(before) => format!("grew from CC {before} to {complexity}"),
    };
    format!(
        "::error file={},line={}::{name} {what}, over the CC {HIGH_COMPLEXITY} limit. Move the new \
         branches into their own function. If this is deliberate, put a `{WAIVER}: <reason>` \
         comment on the line above it.",
        hot.file, hot.line
    )
}

/// Returns each failure of this run, as a message to print. An empty list is a pass.
pub(crate) fn decide(input: &Input) -> Vec<String> {
    if let Some(failure) = stop(input) {
        return vec![failure];
    }
    let mut failures = input
        .base
        .map_or(Vec::new(), |base| delta_failures(input, base));
    failures.extend(input.hot.iter().map(hot_failure));
    failures.extend(threshold_failures(input));
    failures
}
