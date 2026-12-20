//! The config of the slop gate: the files to measure and the limits.
//!
//! A typo must not switch the gate off, so an unknown key, an absent limit and an empty list of
//! languages are errors.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Deserializer};

/// A language that the structural rules cover. Each one has a file in `structural/`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Language {
    /// `.ts`, `.mts`, `.cts` and `.tsx`.
    Typescript,
    /// `.swift`.
    Swift,
    /// `.kt`.
    Kotlin,
    /// `.rs`.
    Rust,
}

/// The files of one language to measure.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Files {
    /// Globs of the files to measure, relative to the root.
    pub(crate) include: Vec<String>,
    /// Globs of the files to leave out, also when `include` matches them.
    #[serde(default)]
    pub(crate) exclude: Vec<String>,
}

/// One limit for each metric. `null` turns a limit off, and an absent key is an error.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Limits {
    /// The limit of erosion.
    #[serde(deserialize_with = "number_or_null")]
    pub(crate) erosion: Option<f64>,
    /// The limit of verbosity.
    #[serde(deserialize_with = "number_or_null")]
    pub(crate) verbosity: Option<f64>,
}

/// Reads a number or `null`. Serde then reports an absent key, which it accepts by default.
fn number_or_null<'de, D: Deserializer<'de>>(value: D) -> Result<Option<f64>, D::Error> {
    Option::deserialize(value)
}

/// The config file of one repository.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Config {
    /// A comment for people.
    #[serde(rename = "$comment", default)]
    _comment: serde::de::IgnoredAny,
    /// The files to measure in each language.
    pub(crate) languages: BTreeMap<Language, Files>,
    /// How much one change can move each metric. This is the main gate.
    pub(crate) max_delta: Limits,
    /// An optional absolute limit. One change can use all of it, so it is not the main gate.
    pub(crate) thresholds: Limits,
    /// Fail a complex function that is new or that grew.
    #[serde(default)]
    pub(crate) hot_callables: bool,
    /// The version of the rule pack that gave `thresholds`.
    pub(crate) calibrated_at_rule_pack_version: u32,
}

impl Config {
    /// Reads and checks the config file.
    pub(crate) fn load(path: &Path) -> Result<Config> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("no config at {}", path.display()))?;
        Config::parse(&text).with_context(|| format!("{} is not a usable config", path.display()))
    }

    /// Parses and checks the text of a config file.
    pub(crate) fn parse(text: &str) -> Result<Config> {
        let config: Config = serde_json::from_str(text)?;
        ensure!(
            !config.languages.is_empty(),
            "`languages` is empty, so nothing would be measured"
        );
        for (language, files) in &config.languages {
            ensure!(
                !files.include.is_empty(),
                "`include` of {language:?} is empty"
            );
        }
        Ok(config)
    }
}
