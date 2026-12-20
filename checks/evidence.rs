//! Pull request check: the body has each required section, a client-visible change has a
//! screenshot or a recording in `## Test Evidence`, and the size is near the soft limit.

use std::sync::LazyLock;

use anyhow::{Context, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use regex::Regex;
use serde::Deserialize;

/// The label that says a client change has no visible effect.
const NO_VISUAL_CHANGE: &str = "no-visual-change";

/// A screenshot or a recording in the HTML of the body: an img or video tag, or a media URL.
static EVIDENCE: LazyLock<Regex> = LazyLock::new(|| {
    let tag = r#"<(img|video)\b[^>]*\bsrc=["']?[^"'\s>]"#;
    let upload = r"https://github\.com/user-attachments/(assets|files)/\S+";
    let media = r#"https?://[^\s"<>]+\.(png|jpe?g|gif|webp|heic|mp4|mov|webm|m4v)(\?\S*)?"#;
    Regex::new(&format!("(?i){tag}|{upload}|{media}")).expect("a valid pattern")
});

/// The start of the block that a bot adds between its begin and end comments, with its badge.
static BOT_BEGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--\s*([\w-]+)-begin\s*-->").expect("a valid pattern"));

/// The parts of the HTML that show no image: code blocks, code spans and comments.
static NOT_VISIBLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<pre\b.*?</pre>|<code\b.*?</code>|<!--.*?-->").expect("a valid pattern")
});

/// A level-2 heading, and its title.
static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}##[ \t]+(.*?)[ \t]*$").expect("a valid pattern"));

/// A heading that ends a level-2 section.
static NEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ {0,3}#{1,2}(?:[ \t]|$)").expect("a valid pattern"));

/// The settings that differ between repositories.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Config {
    /// Globs of the files that a user sees.
    pub(crate) client_paths: Vec<String>,
    /// The level-2 headings that each body must have.
    pub(crate) required_sections: Vec<String>,
    /// The number of changed files that gives a warning.
    pub(crate) max_files: usize,
}

/// The parts of a pull request that the rules read.
pub(crate) struct PullRequest {
    /// The Markdown body.
    pub(crate) body: String,
    /// The label names.
    pub(crate) labels: Vec<String>,
    /// The path of each changed file.
    pub(crate) changed_paths: Vec<String>,
}

/// One result of the check. Only an error fails the job.
#[derive(Debug, PartialEq)]
pub(crate) enum Finding {
    /// The author must repair the pull request.
    Error(String),
    /// The author can continue.
    Warning(String),
}

/// Returns the text below a level-2 heading, or `None` when the body does not have the heading.
pub(crate) fn section(body: &str, heading: &str) -> Option<String> {
    let mut lines = body.lines();
    lines.find(|line| {
        TITLE
            .captures(line)
            .is_some_and(|title| &title[1] == heading)
    })?;
    let text: Vec<&str> = lines.take_while(|line| !NEXT.is_match(line)).collect();
    Some(text.join("\n"))
}

/// Returns `markdown` without the blocks that bots add.
fn without_bot_blocks(markdown: &str) -> String {
    let mut text = markdown.to_string();
    let mut from = 0;
    while let Some(begin) = BOT_BEGIN.captures_at(&text, from) {
        let start = begin.get(0).expect("the full match").range();
        let end = format!(r"<!--\s*{}-end\s*-->", regex::escape(&begin[1]));
        let end = Regex::new(&end).expect("a valid pattern");
        match end.find_at(&text, start.end).map(|end| end.end()) {
            Some(end) => {
                text.replace_range(start.start..end, "");
                from = start.start;
            }
            None => from = start.end,
        }
    }
    text
}

/// Tells if the Markdown shows a screenshot or a recording to a person who opens the page.
fn shows_evidence(markdown: &str) -> bool {
    let markdown = without_bot_blocks(markdown);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, pulldown_cmark::Parser::new(&markdown));
    EVIDENCE.is_match(&NOT_VISIBLE.replace_all(&html, ""))
}

/// Compiles globs in which a `*` does not match a slash.
pub(crate) fn globs(patterns: &[String]) -> Result<GlobSet> {
    let mut globs = GlobSetBuilder::new();
    for pattern in patterns {
        globs.add(GlobBuilder::new(pattern).literal_separator(true).build()?);
    }
    Ok(globs.build()?)
}

/// Returns each finding for one pull request. An empty list is a pass.
pub(crate) fn findings(pr: &PullRequest, config: &Config) -> Result<Vec<Finding>> {
    let is_empty =
        |heading: &str| section(&pr.body, heading).is_none_or(|text| text.trim().is_empty());
    let mut found: Vec<Finding> = config
        .required_sections
        .iter()
        .filter(|heading| is_empty(heading))
        .map(|heading| Finding::Error(format!("the section \"## {heading}\" is absent or empty")))
        .collect();
    let client = globs(&config.client_paths)?;
    let client_visible = pr.changed_paths.iter().any(|path| client.is_match(path));
    let exempt = pr.labels.iter().any(|label| label == NO_VISUAL_CHANGE);
    let evidence = section(&pr.body, "Test Evidence").unwrap_or_default();
    if client_visible && !exempt && !shows_evidence(&evidence) {
        found.push(Finding::Error(format!(
            "client-visible change with no screenshot or recording in ## Test Evidence. \
             Add one, or set the {NO_VISUAL_CHANGE} label."
        )));
    }
    let changed = pr.changed_paths.len();
    if changed > config.max_files {
        let limit = config.max_files;
        found.push(Finding::Warning(format!(
            "{changed} files changed, the soft limit is {limit}"
        )));
    }
    Ok(found)
}

/// Reads the pull request from the environment and prints each finding.
pub(crate) fn run(config_path: &str) -> Result<bool> {
    let text = std::fs::read_to_string(config_path).with_context(|| config_path.to_string())?;
    let config: Config = serde_json::from_str(&text).with_context(|| config_path.to_string())?;
    // A run with no list of files would pass a client change, so an absent list is an error.
    let paths_file = std::env::var("PATHS_FILE").context("PATHS_FILE is not set")?;
    let paths = std::fs::read_to_string(&paths_file).with_context(|| paths_file.clone())?;
    let labels = std::env::var("LABELS").unwrap_or_default();
    let pr = PullRequest {
        body: std::env::var("BODY").unwrap_or_default(),
        labels: labels.split(',').map(str::to_string).collect(),
        changed_paths: paths.lines().map(str::to_string).collect(),
    };
    let found = findings(&pr, &config)?;
    for finding in &found {
        match finding {
            Finding::Error(message) => println!("::error::pr-evidence: {message}"),
            Finding::Warning(message) => println!("::warning::pr-evidence: {message}"),
        }
    }
    if found.is_empty() {
        println!("pr-evidence: ok");
    }
    Ok(!found
        .iter()
        .any(|finding| matches!(finding, Finding::Error(_))))
}
