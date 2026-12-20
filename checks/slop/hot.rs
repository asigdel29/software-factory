//! The ratchet for complex functions: one above the limit must not be new and must not grow.
//!
//! Erosion is a share of the full repository, so a few branches in a function that is already
//! complex can stay inside the limit of one change. This rule looks at each function.

use std::collections::HashMap;

use serde::Serialize;

use super::callables::Callable;
use super::metrics::is_high_complexity;

/// One callable that breaks the ratchet.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HotCallable {
    /// The path, relative to the root.
    pub(crate) file: String,
    /// The first line, from 1.
    pub(crate) line: usize,
    /// The name, when the parser found one.
    pub(crate) name: Option<String>,
    /// The complexity on the head.
    pub(crate) complexity: usize,
    /// The complexity on the base, or `None` for a new callable.
    pub(crate) base_complexity: Option<usize>,
}

/// The file and the name of a callable.
type Key<'a> = (&'a str, Option<&'a str>);

/// Groups callables by file and name. Each group has the most complex one first.
fn groups(callables: &[Callable]) -> HashMap<Key<'_>, Vec<&Callable>> {
    let mut groups: HashMap<Key, Vec<&Callable>> = HashMap::new();
    for callable in callables {
        let key = (callable.file.as_str(), callable.name.as_deref());
        groups.entry(key).or_default().push(callable);
    }
    for group in groups.values_mut() {
        group.sort_by_key(|callable| std::cmp::Reverse(callable.complexity));
    }
    groups
}

/// Returns the callables above the limit that are new or more complex than on the base.
///
/// Callables with one name in one file are compared by rank, the most complex with the most
/// complex, so a simple function with the same name does not move the pairs. When the base file
/// has no callable with the name, the only callable with that name in another file is the match:
/// that follows a function that moved. A renamed function is new.
pub(crate) fn find(head: &[Callable], base: &[Callable]) -> Vec<HotCallable> {
    let base_groups = groups(base);
    let moved_from = |name: Option<&str>| {
        let mut same = base
            .iter()
            .filter(|c| name.is_some() && c.name.as_deref() == name);
        same.next().filter(|_| same.next().is_none())
    };
    let mut hot = Vec::new();
    for (key, group) in groups(head) {
        for (rank, callable) in group.into_iter().enumerate() {
            let before = match base_groups.get(&key) {
                Some(group) => group.get(rank).copied(),
                None => moved_from(key.1),
            };
            let before = before.map(|callable| callable.complexity);
            let grew = before.is_none_or(|before| callable.complexity > before);
            if is_high_complexity(callable) && !callable.waived && grew {
                hot.push(HotCallable {
                    file: callable.file.clone(),
                    line: callable.start_line + 1,
                    name: callable.name.clone(),
                    complexity: callable.complexity,
                    base_complexity: before,
                });
            }
        }
    }
    hot.sort_by(|a, b| {
        let order = b.complexity.cmp(&a.complexity);
        order.then_with(|| (&a.file, a.line).cmp(&(&b.file, b.line)))
    });
    hot
}
