//! Rule tag check: each rule in the `## Rules` section of a guide names the check that enforces
//! it, or says that a person must judge it. A rule with no tag is prose that nothing proves.

use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result};
use regex::Regex;

/// A tag at any place in a rule: `[check: name, name]` or `[judgment]`.
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(?:check: ([^\]]+)|judgment)\]").expect("a valid pattern"));

/// The start of a list item, and its text.
static ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*]|\d+\.)\s+(.*)").expect("a valid pattern"));

/// A check name that is a path: it has a slash or a file extension.
static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/|\.\w+$").expect("a valid pattern"));

/// One list item.
pub(crate) struct Item {
    /// The line where the item starts, from 1.
    line: usize,
    /// The text, with its continuation lines.
    text: String,
}

/// Returns the lines with each fenced block made blank, so a list in an example is not a rule.
fn without_fences(text: &str) -> Vec<&str> {
    let mut fenced = false;
    text.lines()
        .map(|line| {
            let fence = line.trim_start().starts_with("```");
            fenced ^= fence;
            if fence || fenced { "" } else { line }
        })
        .collect()
}

/// Returns the list items below `## Rules`, or of the full text when it has no such heading.
pub(crate) fn rule_items(text: &str) -> Vec<Item> {
    let lines = without_fences(text);
    let heading = lines.iter().position(|line| line.trim_end() == "## Rules");
    let first = heading.map_or(0, |index| index + 1);
    let next = lines[first..]
        .iter()
        .position(|line| line.starts_with("## "));
    let last = match (heading, next) {
        (Some(_), Some(count)) => first + count,
        _ => lines.len(),
    };
    let mut items: Vec<Item> = Vec::new();
    let mut open = false;
    for (index, line) in lines[..last].iter().enumerate().skip(first) {
        if let Some(start) = ITEM.captures(line) {
            let text = start[1].to_string();
            items.push(Item {
                line: index + 1,
                text,
            });
            open = true;
        } else if open && line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            let item = items.last_mut().expect("an open item");
            item.text.push(' ');
            item.text.push_str(line.trim());
        } else {
            open = false;
        }
    }
    items
}

/// Returns one finding for each rule that does not have exactly one tag, and for each tag that
/// names a path that `exists` does not accept.
pub(crate) fn findings(items: &[Item], exists: impl Fn(&str) -> bool) -> Vec<String> {
    let of_item = |Item { line, text }: &Item| {
        let tags: Vec<_> = TAG.captures_iter(text).collect();
        let [tag] = tags.as_slice() else {
            return vec![format!(
                "{line}: a rule needs one [check: ...] tag or one [judgment] tag"
            )];
        };
        let names = tag.get(1).map_or("", |names| names.as_str());
        names
            .split(',')
            .map(str::trim)
            .filter(|name| PATH.is_match(name) && !name.contains(' ') && !exists(name))
            .map(|name| format!("{line}: [check: {name}] names a path that does not exist"))
            .collect()
    };
    items.iter().flat_map(of_item).collect()
}

/// Checks each guide and prints each finding. A path in a tag is relative to the guide.
pub(crate) fn run(guides: &[&str]) -> Result<bool> {
    let mut pass = true;
    for guide in guides {
        let text = std::fs::read_to_string(guide).with_context(|| guide.to_string())?;
        let root = Path::new(guide).parent().unwrap_or(Path::new(""));
        let items = rule_items(&text);
        let found = findings(&items, |path| root.join(path).exists());
        for finding in &found {
            eprintln!("{guide}:{finding}");
        }
        let count = items.len();
        println!(
            "rules: {guide}: {} finding(s) in {count} rule(s)",
            found.len()
        );
        pass &= found.is_empty();
    }
    Ok(pass)
}
