//! The slop gate: measures the two code-degradation metrics of SlopCodeBench
//! (arXiv:2603.24755), and fails a change that moves them faster than a typical human commit.
//!
//! - Erosion is the share of complexity mass in functions that are already complex.
//! - Verbosity is the share of source lines that are duplicated or that a slop rule flags.
//!
//! It also fails a new or growing complex function, and a new copied block. Lower is better for
//! both metrics. Never raise a limit to make a failed build pass.

mod callables;
mod clones;
mod config;
mod gate;
mod git;
mod hot;
mod measure;
mod metrics;
mod report;
mod scan;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::json;

use config::Config;
use measure::Measurement;

/// The flags of one run.
#[derive(Debug, Default)]
struct Options {
    /// The folder to measure. The default is the current folder.
    root: PathBuf,
    /// The config file. The default is `slop.config.json` in `root`.
    config: Option<PathBuf>,
    /// The revision to gate the change against.
    base: Option<String>,
    /// Print the report and pass.
    report: bool,
    /// Print the JSON and pass.
    json: bool,
    /// Also write the JSON to this file.
    json_out: Option<PathBuf>,
}

/// Parses the flags. An unknown flag and a flag with no value are errors.
fn parse(flags: &[&str]) -> Result<Options> {
    let mut options = Options {
        root: PathBuf::from("."),
        ..Options::default()
    };
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        let mut value = || match flags.next() {
            Some(value) if !value.is_empty() => Ok(*value),
            _ => bail!("{flag} needs a value"),
        };
        match *flag {
            "--root" => options.root = value()?.into(),
            "--config" => options.config = Some(value()?.into()),
            "--base" => options.base = Some(value()?.to_string()),
            "--json-out" => options.json_out = Some(value()?.into()),
            "--report" => options.report = true,
            "--json" => options.json = true,
            _ => bail!("unknown flag {flag}"),
        }
    }
    Ok(options)
}

/// What one run measured: the head, and with a base also the change.
struct Run {
    /// The tree under test.
    head: Measurement,
    /// The merge base, when there is a base.
    base: Option<Measurement>,
    /// The complex functions that are new or that grew.
    hot: Vec<hot::HotCallable>,
    /// The copied blocks that the change wrote.
    clones: Vec<String>,
}

/// Measures the head, and with a base also the merge base in a temporary worktree.
///
/// The two sides use this engine and this config, so a delta shows only a change of the source.
fn measure_run(config: &Config, root: &Path, base: Option<&str>) -> Result<Run> {
    let head = measure::measure(config, root)?;
    let Some(reference) = base else {
        return Ok(Run {
            head,
            base: None,
            hot: Vec::new(),
            clones: Vec::new(),
        });
    };
    let reference = git::resolve_base(reference, root)?;
    let worktree = git::Worktree::new(&reference, root)?;
    let base = measure::measure(config, worktree.root())?;
    let hot = match config.hot_callables {
        true => hot::find(&head.callables, &base.callables),
        false => Vec::new(),
    };
    let clones = clones::new_blocks(&head.files(), root, &reference)?;
    Ok(Run {
        head,
        base: Some(base),
        hot,
        clones,
    })
}

/// Runs the slop gate. Returns true when the change passes, and always with `--report` or `--json`.
pub(crate) fn run(flags: &[&str]) -> Result<bool> {
    let options = parse(flags)?;
    // The analysers report resolved paths, and a temporary folder can be behind a link.
    let root =
        std::fs::canonicalize(&options.root).with_context(|| options.root.display().to_string())?;
    let config_path = options
        .config
        .unwrap_or_else(|| root.join("slop.config.json"));
    let config = Config::load(&config_path)?;
    let run = measure_run(&config, &root, options.base.as_deref())?;

    let base = run.base.as_ref().map(|base| &base.metrics);
    let json = serde_json::to_string_pretty(&json!({
        "head": run.head.metrics,
        "base": base,
        "hot": run.hot,
        "newClones": run.clones,
    }))?;
    if let Some(path) = &options.json_out {
        std::fs::write(path, format!("{json}\n")).with_context(|| path.display().to_string())?;
    }
    if options.json {
        println!("{json}");
        return Ok(true);
    }
    println!("{}", report::format(&run.head, base, &config));
    if options.report {
        return Ok(true);
    }
    let mut failures = gate::decide(&gate::Input {
        config: &config,
        config_path: &config_path,
        head: &run.head.metrics,
        base,
        hot: &run.hot,
    });
    failures.extend(run.clones);
    for failure in &failures {
        println!("\n{failure}");
    }
    Ok(failures.is_empty())
}
