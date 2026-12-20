//! Finds the callables of one file, with the complexity and the source lines of each one.
//!
//! A decision point counts toward the INNERMOST callable that contains it. An inline closure is
//! not a callable, so its branches count toward the function that owns it. A named nested
//! function has its own entry. Radon does the same for Python.

use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use super::scan::Match;

/// The comment that exempts the callable or the copied block below it.
///
/// It is a comment, so a reviewer sees the exception.
pub(crate) const WAIVER: &str = "slopgate-allow";

/// The name of a callable that has no identifier in the source, by the prefix of its rule id.
const INTRINSIC_NAMES: [(&str, &str); 6] = [
    ("callable-init", "init"),
    ("callable-deinit", "deinit"),
    ("callable-anonymous-initializer", "init"),
    ("callable-secondary-constructor", "constructor"),
    ("callable-getter", "get"),
    ("callable-setter", "set"),
];

/// One measured callable.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Callable {
    /// The path, relative to the root.
    pub(crate) file: String,
    /// The first byte.
    pub(crate) start: usize,
    /// The first line, from 0.
    pub(crate) start_line: usize,
    /// McCabe cyclomatic complexity: 1 and the number of decision points.
    pub(crate) complexity: usize,
    /// The source lines. Blank lines and comment lines do not count.
    pub(crate) sloc: usize,
    /// The name, when the parser found one.
    pub(crate) name: Option<String>,
    /// True when a waiver comment ends on the line above.
    pub(crate) waived: bool,
}

/// Returns the innermost match in `by_size` (smallest first) that contains a byte.
fn innermost(by_size: &[&Match], byte: usize) -> Option<usize> {
    by_size
        .iter()
        .position(|m| (m.start..m.end).contains(&byte))
}

/// Returns the matches whose rule id has a prefix, smallest first.
fn of_kind<'a>(matches: &'a [Match], prefix: &str) -> Vec<&'a Match> {
    let mut found: Vec<&Match> = matches
        .iter()
        .filter(|m| m.rule.starts_with(prefix))
        .collect();
    found.sort_by_key(|m| (m.end - m.start, m.start));
    found
}

/// Returns the bytes of the extra decision points in Swift conditions with two or more clauses.
///
/// In `if let x = a, let y = b`, the comma is an AND. The first clause is the `if` itself, so a
/// statement with n bindings adds n - 1 decision points.
fn extra_clauses(matches: &[Match]) -> Vec<usize> {
    let mut statements = of_kind(matches, "dp-if");
    statements.extend(of_kind(matches, "dp-guard"));
    statements.sort_by_key(|m| m.end - m.start);
    let mut owned: HashMap<usize, usize> = HashMap::new();
    for binding in of_kind(matches, "meta-condition-binding") {
        if let Some(statement) = innermost(&statements, binding.start) {
            *owned.entry(statements[statement].start).or_default() += 1;
        }
    }
    owned
        .into_iter()
        .flat_map(|(start, count)| std::iter::repeat_n(start, count - 1))
        .collect()
}

/// Returns the name of a callable: the kind for an initializer or an accessor, or its identifier.
fn name_of(callable: &Match, names: &[&Match]) -> Option<String> {
    let identifier = names.iter().find(|name| name.start == callable.start);
    let intrinsic = INTRINSIC_NAMES
        .iter()
        .find(|(prefix, _)| callable.rule.starts_with(prefix));
    identifier
        .and_then(|name| name.name.clone())
        .or_else(|| intrinsic.map(|(_, name)| (*name).to_string()))
}

/// Returns the callables of one file, from its structural matches and its source lines.
///
/// A decision point outside each callable is top-level control flow, and it does not count.
pub(crate) fn find(file: &str, matches: &[Match], source_lines: &BTreeSet<usize>) -> Vec<Callable> {
    let spans = of_kind(matches, "callable-");
    let mut complexity = vec![1; spans.len()];
    let decisions = of_kind(matches, "dp-").into_iter().map(|m| m.start);
    for byte in decisions.chain(extra_clauses(matches)) {
        if let Some(owner) = innermost(&spans, byte) {
            complexity[owner] += 1;
        }
    }
    let names = of_kind(matches, "meta-name");
    let waivers: BTreeSet<usize> = of_kind(matches, "meta-comment")
        .iter()
        .filter(|comment| comment.text.contains(WAIVER))
        .map(|comment| comment.end_line + 1)
        .collect();
    let callable = |(span, complexity): (&&Match, usize)| Callable {
        file: file.to_string(),
        start: span.start,
        start_line: span.start_line,
        complexity,
        sloc: source_lines.range(span.start_line..=span.end_line).count(),
        name: name_of(span, &names),
        waived: waivers.contains(&span.start_line),
    };
    spans.iter().zip(complexity).map(callable).collect()
}
