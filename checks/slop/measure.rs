//! The measurement: the files of a repository in, the metrics and the callables out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;

use super::callables::{self, Callable};
use super::clones;
use super::config::{Config, Files};
use super::git;
use super::metrics::{Line, Metrics};
use super::scan::{Match, Pack, rule_pack_version};
use crate::evidence::globs;

/// The result for one tree.
#[derive(Default)]
pub(crate) struct Measurement {
    /// The metrics and their counts.
    pub(crate) metrics: Metrics,
    /// Each callable, in the order of the files and of the source.
    pub(crate) callables: Vec<Callable>,
    /// The source lines of each file, from 0.
    source_lines: BTreeMap<String, BTreeSet<usize>>,
}

impl Measurement {
    /// Returns the path of each measured file.
    pub(crate) fn files(&self) -> Vec<String> {
        self.source_lines.keys().cloned().collect()
    }
}

/// The result for one file.
struct FileScan {
    /// The path, relative to the root.
    file: String,
    /// The callables of the file.
    callables: Vec<Callable>,
    /// The source lines, from 0.
    source_lines: BTreeSet<usize>,
    /// The source lines that a slop rule flagged.
    flagged: Vec<usize>,
}

/// Returns the files that the globs select, sorted. A hidden file does not count.
///
/// Git lists the files, so a file that git ignores does not count. The base worktree has none of
/// those files, and the two sides must measure the same kind of tree.
fn resolve_files(files: &Files, root: &Path) -> Result<Vec<String>> {
    let args = [
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ];
    let listed = git::git(&args, root)?;
    let include = globs(&files.include)?;
    let exclude = globs(&files.exclude)?;
    let is_hidden = |file: &str| file.split('/').any(|part| part.starts_with('.'));
    let found: BTreeSet<&str> = listed
        .split('\0')
        .filter(|file| include.is_match(file) && !exclude.is_match(file) && !is_hidden(file))
        .filter(|file| root.join(file).is_file())
        .collect();
    Ok(found.into_iter().map(str::to_string).collect())
}

/// Returns the lines, from 0, that contain code. Blank lines and comment lines do not count.
pub(crate) fn source_lines(source: &str, comments: &[&Match]) -> BTreeSet<usize> {
    let mut code = source.as_bytes().to_vec();
    for comment in comments {
        for byte in &mut code[comment.start..comment.end] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
    let lines = code.split(|byte| *byte == b'\n').enumerate();
    lines
        .filter(|(_, line)| !line.trim_ascii().is_empty())
        .map(|(number, _)| number)
        .collect()
}

/// Measures one file. A file that is not UTF-8 is an error, because the parser cannot read it.
fn scan_file(pack: &Pack, root: &Path, file: &str) -> Result<FileScan> {
    let source = std::fs::read_to_string(root.join(file))
        .with_context(|| format!("{file}: fix the file, or exclude it"))?;
    let (structural, slop) = pack.scan(&source);
    let is_comment = |m: &&Match| m.rule.starts_with("meta-comment");
    let comments: Vec<&Match> = structural.iter().filter(is_comment).collect();
    let source_lines = source_lines(&source, &comments);
    let flagged = slop
        .iter()
        .flat_map(|m| source_lines.range(m.start_line..=m.end_line))
        .copied()
        .collect();
    Ok(FileScan {
        file: file.to_string(),
        callables: callables::find(file, &structural, &source_lines),
        source_lines,
        flagged,
    })
}

/// Scans the files of each language. A file that cannot be read stops the run, because a partial
/// scan gives a wrong number that looks correct.
fn scan_files(config: &Config, root: &Path) -> Result<Vec<FileScan>> {
    let mut scans = Vec::new();
    for (language, files) in &config.languages {
        let files = resolve_files(files, root)?;
        for (grammar, extensions) in language.grammars() {
            let has_grammar = |file: &&String| {
                let extension = Path::new(file.as_str()).extension();
                extension.is_some_and(|found| extensions.iter().any(|known| found == *known))
            };
            let files: Vec<&String> = files.iter().filter(has_grammar).collect();
            let pack = Pack::new(*language, *grammar)?;
            let results = files
                .par_iter()
                .map(|file| scan_file(&pack, root, file))
                .collect::<Result<Vec<FileScan>>>()?;
            scans.extend(results);
        }
    }
    Ok(scans)
}

/// Measures the repository at `root`. Two runs on one tree give the same numbers.
pub(crate) fn measure(config: &Config, root: &Path) -> Result<Measurement> {
    let mut result = Measurement::default();
    let mut flagged: BTreeSet<Line> = BTreeSet::new();
    for scan in scan_files(config, root)? {
        flagged.extend(scan.flagged.iter().map(|line| (scan.file.clone(), *line)));
        result.callables.extend(scan.callables);
        result.source_lines.insert(scan.file, scan.source_lines);
    }
    // A sum of floats depends on the order.
    result
        .callables
        .sort_by(|a, b| (&a.file, a.start).cmp(&(&b.file, b.start)));
    let copied = clones::lines(&result.source_lines, root);
    let loc = result.source_lines.values().map(BTreeSet::len).sum();
    result.metrics = Metrics {
        files: result.source_lines.len(),
        rule_pack_version: rule_pack_version()?,
        ..Metrics::new(&result.callables, &flagged, &copied, loc)
    };
    Ok(result)
}
