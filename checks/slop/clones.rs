//! Finds copied blocks: for the verbosity metric, and for the new blocks of a change.
//!
//! The detector is the engine of jscpd. It compares tokens, so it also finds a copy with a
//! different layout.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use anyhow::Result;
use cpd_finder::orchestrate::{RunConfig, run as detect};
use regex::Regex;

use super::callables::WAIVER;
use super::git;
use super::metrics::Line;

/// The smallest block that counts for a metric or a check.
struct Size {
    /// The number of lines.
    lines: usize,
    /// The number of tokens.
    tokens: usize,
}

/// The size for verbosity. A change of this value moves the metric of each repository.
const METRIC: Size = Size {
    lines: 5,
    tokens: 50,
};

/// The size for a new block. A shorter repeat is a common idiom.
const NEW_BLOCK: Size = Size {
    lines: 10,
    tokens: 100,
};

/// A side of a clone is new when the change wrote this share of its lines.
const NEW_SHARE: f64 = 0.8;

/// One side of a clone.
#[derive(Clone, Debug)]
pub(crate) struct Side {
    /// The path, relative to the root.
    pub(crate) file: String,
    /// The first line, from 1.
    pub(crate) start: usize,
    /// The last line, from 1.
    pub(crate) end: usize,
}

/// Returns the two sides of each block that occurs two times in `files`.
fn find<'a>(files: impl Iterator<Item = &'a String>, root: &Path, size: &Size) -> Vec<[Side; 2]> {
    let config = RunConfig {
        paths: files.map(|file| root.join(file)).collect(),
        min_lines: size.lines,
        min_tokens: size.tokens,
        no_gitignore: true,
        ..RunConfig::default()
    };
    if config.paths.is_empty() {
        return Vec::new();
    }
    let side = |fragment: &cpd_core::models::Fragment| Side {
        file: relative(&fragment.source_id, root),
        start: fragment.start.line as usize,
        end: fragment.end.line as usize,
    };
    let found = detect(&config).expect("only a clone pass can fail, and there is none");
    let pairs = found.clones.iter();
    pairs
        .map(|clone| [side(&clone.fragment_a), side(&clone.fragment_b)])
        .collect()
}

/// Returns a path relative to the root.
fn relative(path: &str, root: &Path) -> String {
    let path = Path::new(path);
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Returns each source line that is in a copied block.
///
/// A block also contains blank lines and comment lines. The metric counts source lines only, so
/// those lines do not count here.
pub(crate) fn lines(
    source_lines: &BTreeMap<String, BTreeSet<usize>>,
    root: &Path,
) -> BTreeSet<Line> {
    let mut copied = BTreeSet::new();
    for Side { file, start, end } in find(source_lines.keys(), root, &METRIC).iter().flatten() {
        if let Some(code) = source_lines.get(file) {
            let lines = code.range(start - 1..=end - 1);
            copied.extend(lines.map(|line| (file.clone(), *line)));
        }
    }
    copied
}

/// The added lines of a change: the file and the line number, from 1.
pub(crate) type Added = HashSet<(String, usize)>;

/// Returns the lines that a `git diff -U0` adds.
pub(crate) fn added_lines(diff: &str) -> Added {
    static HUNK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@").expect("a valid pattern")
    });
    let mut added = Added::new();
    let mut file = "";
    // An added line can look like a header, so a header counts only before the first hunk.
    let mut header = false;
    for line in diff.lines() {
        header |= line.starts_with("diff --git ");
        if let Some(path) = line.strip_prefix("+++ ").filter(|_| header) {
            file = path.strip_prefix("b/").unwrap_or(path);
        }
        let Some(hunk) = HUNK.captures(line) else {
            continue;
        };
        header = false;
        let number = |group: usize| {
            hunk.get(group)
                .map(|text| text.as_str().parse().unwrap_or(0))
        };
        let start = number(1).unwrap_or(0);
        let count = number(2).unwrap_or(1);
        added.extend((start..start + count).map(|line| (file.to_string(), line)));
    }
    added
}

/// Tells if the change wrote most of the lines of one side.
pub(crate) fn is_new(side: &Side, added: &Added) -> bool {
    let is_added = |line: &usize| added.contains(&(side.file.clone(), *line));
    let fresh = (side.start..=side.end).filter(is_added).count();
    fresh as f64 >= NEW_SHARE * (side.end - side.start + 1) as f64
}

/// Tells if most lines of a block are import lines. A bare name is an import line only in a list
/// that `import {` or `export {` opens, so a copied function or a copied object is not a list.
pub(crate) fn is_import_block(lines: &[&str]) -> bool {
    static IMPORT: LazyLock<Regex> = LazyLock::new(|| {
        let script = r"import\b|export\s*[{*]|\}\s*from\s|package\s|@file:";
        let rust = r"(pub(\([a-z]+\))?\s+)?(use|mod)\s";
        Regex::new(&format!(r"^\s*({script}|{rust})")).expect("a valid pattern")
    });
    static OPEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\s*(import\b[^;()]*|export(\s+type)?\s*)\{\s*$").expect("a valid pattern")
    });
    static CLOSE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*\}\s*from\s").expect("a valid pattern"));
    let code = || lines.iter().filter(|line| !line.trim().is_empty());
    // The block can start in the middle of a list.
    let mut in_list =
        code().any(|line| CLOSE.is_match(line)) && !code().any(|line| OPEN.is_match(line));
    let mut imports = 0;
    for line in code() {
        imports += usize::from(in_list || IMPORT.is_match(line));
        in_list = OPEN.is_match(line) || (in_list && !CLOSE.is_match(line));
    }
    imports * 2 >= code().count()
}

/// Returns one message for each block that the change wrote. An import list does not count, and a
/// waiver on the line above exempts one side only.
pub(crate) fn findings(
    clones: &[[Side; 2]],
    added: &Added,
    text: impl Fn(&str) -> String,
) -> Vec<String> {
    let fails = |side: &Side| {
        let text = text(&side.file);
        let lines: Vec<&str> = text.lines().collect();
        let above = side.start.checked_sub(2).and_then(|index| lines.get(index));
        let waived = above.is_some_and(|line| line.contains(&format!("{WAIVER}:")));
        let block = lines.get(side.start - 1..side.end.min(lines.len()));
        !waived && !is_import_block(block.unwrap_or_default())
    };
    let finding = |[first, second]: &[Side; 2]| {
        let sides = [(first, second), (second, first)];
        let (new, other) = sides
            .into_iter()
            .find(|(side, _)| is_new(side, added) && fails(side))?;
        Some(format!(
            "::error file={file},line={start}::new duplicate block, lines {start}-{end} repeat \
             {}:{}-{}. Reuse or extract the shared code. If the copy is deliberate, put a \
             `{WAIVER}: <reason>` comment on the line above it.",
            other.file,
            other.start,
            other.end,
            file = new.file,
            start = new.start,
            end = new.end,
        ))
    };
    clones.iter().filter_map(finding).collect()
}

/// Returns one message for each copied block that the change since `base` wrote.
pub(crate) fn new_blocks(files: &[String], root: &Path, base: &str) -> Result<Vec<String>> {
    // The options set the format that `added_lines` reads, also when the user has a different one.
    let args = [
        "-c",
        "core.quotePath=false",
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "--relative",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        base,
    ];
    let diff = git::git(&args, root)?;
    let added = added_lines(&diff);
    let text = |file: &str| std::fs::read_to_string(root.join(file)).unwrap_or_default();
    let clones = find(files.iter(), root, &NEW_BLOCK);
    Ok(findings(&clones, &added, text))
}
