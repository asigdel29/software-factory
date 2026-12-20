//! Runs the ast-grep rules on one file, and returns what each rule matched.
//!
//! The structural rules in `structural/` find the callables, the decision points and the comments.
//! The slop rules in `rules/` find the wasteful lines. The rules are in the binary.

use anyhow::{Context, Result};
use ast_grep_config::{GlobalRules, RuleConfig, SerializableRuleConfig, from_multiple};
use ast_grep_language::{LanguageExt, SupportLang};
use include_dir::{Dir, include_dir};

use super::config::Language;

/// The rules that find the structure of the code, one file for each language.
static STRUCTURAL: Dir = include_dir!("$CARGO_MANIFEST_DIR/checks/slop/structural");

/// The slop rules, one folder for each language.
static RULES: Dir = include_dir!("$CARGO_MANIFEST_DIR/checks/slop/rules");

/// A compiled rule.
pub(crate) type Rule = RuleConfig<SupportLang>;

/// The part of a file that one rule matched.
#[derive(Clone, Debug)]
pub(crate) struct Match {
    /// The id of the rule. Its prefix gives the meaning of the match (see `callables.rs`).
    pub(crate) rule: String,
    /// The first byte.
    pub(crate) start: usize,
    /// The byte after the last one.
    pub(crate) end: usize,
    /// The first line, from 0.
    pub(crate) start_line: usize,
    /// The last line with text, from 0. A Rust doc comment also contains its newline.
    pub(crate) end_line: usize,
    /// The matched text.
    pub(crate) text: String,
    /// The text that the rule captured as `$NAME`.
    pub(crate) name: Option<String>,
}

/// The rules that apply to one grammar.
pub(crate) struct Pack {
    /// The grammar that parses the files.
    grammar: SupportLang,
    /// The rules that find the structure.
    structural: Vec<Rule>,
    /// The rules that flag a wasteful line.
    slop: Vec<Rule>,
}

impl Language {
    /// Returns the name of the rule file and the rule folder.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Language::Typescript => "typescript",
            Language::Swift => "swift",
            Language::Kotlin => "kotlin",
            Language::Rust => "rust",
        }
    }

    /// Returns each grammar of the language, with its file extensions.
    ///
    /// TypeScript has two, because a `.tsx` file needs its own grammar. The same rules run on
    /// both: the pack changes the language of a rule before it compiles the rule.
    pub(crate) fn grammars(self) -> &'static [(SupportLang, &'static [&'static str])] {
        match self {
            Language::Typescript => &[
                (SupportLang::TypeScript, &["ts", "mts", "cts"]),
                (SupportLang::Tsx, &["tsx"]),
            ],
            Language::Swift => &[(SupportLang::Swift, &["swift"])],
            Language::Kotlin => &[(SupportLang::Kotlin, &["kt"])],
            Language::Rust => &[(SupportLang::Rust, &["rs"])],
        }
    }
}

/// Compiles the rules of one YAML file for a grammar.
pub(crate) fn compile(yaml: &str, grammar: SupportLang) -> Result<Vec<Rule>> {
    let mut rules = Vec::new();
    for mut rule in from_multiple::<SerializableRuleConfig<SupportLang>>(yaml)? {
        rule.language = grammar;
        let id = rule.id.clone();
        rules.push(RuleConfig::try_from(rule, &GlobalRules::default()).context(id)?);
    }
    Ok(rules)
}

/// Returns the version of the slop rules. A new rule can only increase verbosity.
pub(crate) fn rule_pack_version() -> Result<u32> {
    let file = RULES.get_file("VERSION").context("no rules/VERSION")?;
    let text = file.contents_utf8().context("rules/VERSION is not text")?;
    text.trim()
        .parse()
        .context("rules/VERSION is not an integer")
}

/// Returns the name and the text of each slop rule of a language. A language can have none.
pub(crate) fn slop_rules(language: Language) -> Vec<(&'static str, &'static str)> {
    let files = RULES.get_dir(language.name()).map(Dir::files);
    files
        .into_iter()
        .flatten()
        .filter_map(|file| Some((file.path().file_stem()?.to_str()?, file.contents_utf8()?)))
        .collect()
}

impl Pack {
    /// Compiles the rules of a language for one of its grammars.
    pub(crate) fn new(language: Language, grammar: SupportLang) -> Result<Pack> {
        let name = format!("{}.yml", language.name());
        let structural = STRUCTURAL
            .get_file(&name)
            .and_then(|file| file.contents_utf8())
            .with_context(|| format!("no structural/{name}"))?;
        let mut slop = Vec::new();
        for (_, yaml) in slop_rules(language) {
            slop.extend(compile(yaml, grammar)?);
        }
        Ok(Pack {
            grammar,
            structural: compile(structural, grammar)?,
            slop,
        })
    }

    /// Parses `source` one time, and returns the structural matches and the slop matches.
    pub(crate) fn scan(&self, source: &str) -> (Vec<Match>, Vec<Match>) {
        let tree = self.grammar.ast_grep(source);
        let root = tree.root();
        let find = |rules: &[Rule]| {
            let mut found = Vec::new();
            for rule in rules {
                for node in root.find_all(&rule.matcher) {
                    let text = node.text().into_owned();
                    let start_line = node.start_pos().line();
                    found.push(Match {
                        rule: rule.id.clone(),
                        start: node.range().start,
                        end: node.range().end,
                        start_line,
                        end_line: start_line + text.trim_end().matches('\n').count(),
                        name: node.get_env().get_match("NAME").map(|n| n.text().into()),
                        text,
                    });
                }
            }
            found
        };
        (find(&self.structural), find(&self.slop))
    }
}
