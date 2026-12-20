//! Tests of the slop gate: the formulas with values from a hand calculation, the rules on the
//! fixtures in `checks/fixtures/`, and full runs on a temporary repository.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;

use super::callables::{self, Callable};
use super::clones::{Side, added_lines, findings, is_import_block, is_new};
use super::config::{Config, Language};
use super::gate::{Input, decide};
use super::hot::{self, HotCallable};
use super::measure::{Measurement, measure, source_lines};
use super::metrics::{Line, Metrics, mass};
use super::scan::{Match, compile, slop_rules};
use super::{git, measure_run, parse, run};

/// The folder of the fixtures.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("checks/fixtures")
}

/// A config for one language that gates nothing, with the keys of `extra` on top.
fn config(language: &str, include: &[&str], extra: Value) -> Config {
    Config::parse(&config_json(language, include, extra)).unwrap()
}

/// The text of the config that `config` parses.
fn config_json(language: &str, include: &[&str], extra: Value) -> String {
    let mut config = json!({
        "languages": {language: {"include": include}},
        "maxDelta": {"erosion": null, "verbosity": null},
        "thresholds": {"erosion": null, "verbosity": null},
        "calibratedAtRulePackVersion": 1,
    });
    let keys = extra.as_object().unwrap().clone();
    config.as_object_mut().unwrap().extend(keys);
    config.to_string()
}

/// Measures some fixtures of one language.
fn measured(language: &str, files: &[&str]) -> Measurement {
    measure(&config(language, files, json!({})), &fixtures()).unwrap()
}

/// The first line, from 1, and the complexity of each callable.
fn complexities(language: &str, file: &str) -> Vec<(usize, usize)> {
    let callables = measured(language, &[file]).callables;
    let pair = |callable: &Callable| (callable.start_line + 1, callable.complexity);
    callables.iter().map(pair).collect()
}

/// A callable with this complexity and this number of source lines.
fn sized(complexity: usize, sloc: usize) -> Callable {
    Callable {
        complexity,
        sloc,
        ..Callable::default()
    }
}

/// The metrics of some callables, with no flagged line and no copied line.
fn erosion(callables: &[Callable]) -> Metrics {
    Metrics::new(callables, &BTreeSet::new(), &BTreeSet::new(), 0)
}

#[test]
fn mass_is_complexity_times_the_square_root_of_the_lines() {
    assert_eq!(mass(&sized(12, 100)), 120.0);
    assert_eq!(mass(&sized(1, 400)), mass(&sized(2, 100)));
}

#[test]
fn erosion_is_the_share_of_mass_above_the_limit() {
    // 12 * sqrt(100) = 120, 5 * sqrt(25) = 25 and 11 * sqrt(4) = 22. The second one is below 10.
    let metrics = erosion(&[sized(12, 100), sized(5, 25), sized(11, 4)]);
    assert_eq!(metrics.total_mass, 167.0);
    assert_eq!(metrics.high_complexity_mass, 142.0);
    assert_eq!(metrics.high_complexity_callables, 2);
    assert_eq!(metrics.erosion, 142.0 / 167.0);
    assert_eq!(erosion(&[sized(10, 16)]).erosion, 0.0);
    assert_eq!(erosion(&[sized(11, 16)]).erosion, 1.0);
    assert_eq!(erosion(&[sized(12, 100), sized(99, 0)]).callables, 1);
    assert!(erosion(&[]).total_mass.is_sign_positive());
}

#[test]
fn verbosity_counts_a_flagged_and_copied_line_one_time() {
    let lines = |lines: &[(&str, usize)]| -> BTreeSet<Line> {
        let line = |(file, line): &(&str, usize)| (file.to_string(), *line);
        lines.iter().map(line).collect()
    };
    let flagged = lines(&[("a", 1), ("a", 2)]);
    let copied = lines(&[("a", 2), ("a", 3), ("b", 1)]);
    let metrics = Metrics::new(&[], &flagged, &copied, 10);
    assert_eq!(metrics.union_lines, 4);
    assert_eq!(metrics.verbosity, 0.4);
}

/// A match of one rule on a range of bytes. Each line has ten bytes.
fn match_of(rule: &str, start: usize, end: usize) -> Match {
    Match {
        rule: rule.to_string(),
        start,
        end,
        start_line: start / 10,
        end_line: end.saturating_sub(1) / 10,
        text: String::new(),
        name: None,
    }
}

#[test]
fn a_blank_line_and_a_comment_line_are_not_source_lines() {
    // The comment range is in bytes, so the two wide characters must not move it.
    let source = "let a = \"éé\"; // why\n\n   \n/* one\n   two */\nb";
    let comment = |from: &str, to: &str| {
        let end = source.find(to).unwrap() + to.len();
        match_of("meta-comment", source.find(from).unwrap(), end)
    };
    let comments = [comment("//", "why"), comment("/*", "*/")];
    let lines = source_lines(source, &comments.iter().collect::<Vec<_>>());
    assert_eq!(lines, BTreeSet::from([0, 5]));
}

#[test]
fn a_decision_point_counts_toward_the_innermost_callable() {
    let matches = [
        match_of("callable-outer", 0, 100),
        match_of("callable-inner", 40, 60),
        match_of("dp-if", 50, 55),
        match_of("dp-if", 70, 75),
        match_of("dp-logical", 72, 74),
        match_of("dp-if", 500, 505),
    ];
    let callables = callables::find("a", &matches, &BTreeSet::from([0, 2, 4, 99]));
    let found = |start: usize| callables.iter().find(|c| c.start == start).unwrap();
    assert_eq!(callables.len(), 2);
    assert_eq!((found(0).complexity, found(0).sloc), (3, 3));
    assert_eq!((found(40).complexity, found(40).sloc), (2, 1));
}

// The expected complexity of each fixture is in the comments of the fixture.

#[test]
fn typescript_complexity_is_equal_to_the_hand_count() {
    let expected = [
        (7, 1),
        (16, 10),
        (46, 2),
        (53, 2),
        (54, 2),
        (61, 2),
        (66, 1),
        (70, 3),
    ];
    assert_eq!(
        complexities("typescript", "typescript/complexity.ts"),
        expected
    );
    let view = complexities("typescript", "typescript/view.tsx");
    assert!(view.contains(&(8, 4)), "{view:?}");
}

#[test]
fn swift_complexity_is_equal_to_the_hand_count() {
    let expected = [
        (7, 1),
        (17, 11),
        (40, 3),
        (51, 2),
        (60, 2),
        (65, 2),
        (74, 1),
    ];
    assert_eq!(complexities("swift", "swift/complexity.swift"), expected);
    // `if let x = a, let y = b` has the same complexity as `if a != nil && b != nil`.
    let conditions = complexities("swift", "swift/conditions.swift");
    let counts: Vec<usize> = conditions.iter().map(|(_, count)| *count).collect();
    assert_eq!(counts, [3, 3, 2, 4, 3]);
    let metrics = measured("swift", &["swift/complexity.swift"]).metrics;
    assert_eq!(metrics.high_complexity_callables, 1);
}

#[test]
fn kotlin_complexity_is_equal_to_the_hand_count() {
    let expected = [
        (9, 1),
        (19, 13),
        (55, 4),
        (68, 3),
        (69, 2),
        (84, 2),
        (94, 2),
        (102, 2),
        (108, 2),
        (114, 2),
        (122, 2),
    ];
    assert_eq!(complexities("kotlin", "kotlin/complexity.kt"), expected);
}

#[test]
fn rust_complexity_is_equal_to_the_hand_count() {
    let expected = [
        (5, 1),
        (10, 11),
        (37, 4),
        (45, 2),
        (53, 2),
        (54, 2),
        (69, 2),
    ];
    assert_eq!(complexities("rust", "rust/complexity.rs"), expected);
}

#[test]
fn each_callable_has_its_name_and_its_waiver() {
    let names = |language: &str, file: &str| -> Vec<(usize, String, bool)> {
        let callables = measured(language, &[file]).callables;
        let row = |c: Callable| (c.start_line + 1, c.name.unwrap_or_default(), c.waived);
        callables.into_iter().map(row).collect()
    };
    let row = |line: usize, name: &str, waived: bool| (line, name.to_string(), waived);
    assert_eq!(
        names("typescript", "typescript/names.ts"),
        [
            row(4, "runJob", false),
            row(9, "handle", false),
            row(13, "value", false),
            row(19, "run", false),
            row(24, "parse", true),
        ]
    );
    assert_eq!(
        names("kotlin", "kotlin/names.kt"),
        [
            row(4, "init", false),
            row(8, "footer", false),
            row(13, "get", false)
        ]
    );
    assert_eq!(
        names("swift", "swift/names.swift"),
        [
            row(4, "body", false),
            row(8, "footer", false),
            row(13, "init", false)
        ]
    );
    let rust = names("rust", "rust/complexity.rs");
    assert!(rust.contains(&row(69, "waived", true)), "{rust:?}");
}

#[test]
fn a_copied_function_gives_copied_lines_also_behind_a_link() {
    let files = ["kotlin/clone_a.kt", "kotlin/clone_b.kt"];
    assert!(measured("kotlin", &files).metrics.clone_lines > 0);
    let folder = TempDir::new().unwrap();
    let link = folder.path().join("link");
    std::os::unix::fs::symlink(fixtures(), &link).unwrap();
    let path = folder.path().join("slop.config.json");
    std::fs::write(&path, config_json("kotlin", &files, json!({}))).unwrap();
    let out = folder.path().join("out.json");
    let flags = [
        "--root",
        link.to_str().unwrap(),
        "--config",
        path.to_str().unwrap(),
        "--json-out",
        out.to_str().unwrap(),
    ];
    assert!(run(&flags).unwrap());
    let json: Value = serde_json::from_str(&std::fs::read_to_string(out).unwrap()).unwrap();
    assert!(json["head"]["cloneLines"].as_u64().unwrap() > 0);
}

/// The lines, from 0, where a slop rule must fire. Each one has this comment.
const MARKER: &str = "// SLOP";

#[test]
fn each_slop_rule_fires_on_the_marked_lines_of_its_fixture() {
    use ast_grep_language::LanguageExt;
    let mut rules = 0;
    for language in [Language::Typescript, Language::Swift, Language::Kotlin] {
        let (grammar, extensions) = language.grammars()[0];
        for (id, yaml) in slop_rules(language) {
            let file = format!("rules/{}/{id}.{}", language.name(), extensions[0]);
            let source = std::fs::read_to_string(fixtures().join(&file)).expect(&file);
            let marked: BTreeSet<usize> = source
                .lines()
                .enumerate()
                .filter(|(_, line)| line.contains(MARKER))
                .map(|(number, _)| number)
                .collect();
            assert!(!marked.is_empty(), "{file} has no {MARKER} line");
            let tree = grammar.ast_grep(&source);
            let root = tree.root();
            let mut fired = BTreeSet::new();
            for rule in compile(yaml, grammar).unwrap() {
                let matches = root.find_all(&rule.matcher);
                fired.extend(matches.map(|node| node.start_pos().line()));
            }
            assert_eq!(fired, marked, "{file}");
            rules += 1;
        }
    }
    assert!(rules > 0);
}

#[test]
fn the_slop_rules_run_on_each_grammar() {
    let folder = Repository::new();
    let same = "export const a = b ? c : c;\n";
    for name in ["src/a.ts", "src/b.tsx", "src/c.mts"] {
        folder.write(name, same);
    }
    let config = config("typescript", &["src/*.*"], json!({}));
    let metrics = measure(&config, &folder.root()).unwrap().metrics;
    assert_eq!((metrics.files, metrics.flagged_lines), (4, 3));
}

/// A callable with a name, a complexity and a file.
fn named(name: &str, complexity: usize, file: &str) -> Callable {
    Callable {
        name: Some(name.to_string()),
        file: file.to_string(),
        start_line: 9,
        ..sized(complexity, 1)
    }
}

#[test]
fn the_ratchet_fails_a_new_and_a_growing_complex_callable() {
    let found = |head: &[Callable], base: &[Callable]| -> Vec<(usize, Option<usize>)> {
        let hot = hot::find(head, base);
        hot.iter()
            .map(|h| (h.complexity, h.base_complexity))
            .collect()
    };
    let f = |complexity| [named("f", complexity, "a")];
    assert_eq!(found(&f(10), &f(2)), []);
    assert_eq!(found(&f(11), &[]), [(11, None)]);
    assert_eq!(found(&f(97), &f(96)), [(97, Some(96))]);
    assert_eq!(found(&f(96), &f(96)), []);
    assert_eq!(found(&f(40), &f(96)), []);
    let waived = Callable {
        waived: true,
        ..named("f", 30, "a")
    };
    assert_eq!(found(&[waived], &[]), []);
    let two = [named("small", 12, "a"), named("big", 40, "a")];
    assert_eq!(found(&two, &[]), [(40, None), (12, None)]);
}

#[test]
fn the_ratchet_follows_a_move_but_not_a_new_name() {
    let moved = [named("f", 30, "b")];
    assert!(hot::find(&moved, &[named("f", 30, "a")]).is_empty());
    let twice = [named("f", 30, "a"), named("f", 30, "c")];
    assert_eq!(hot::find(&moved, &twice).len(), 1);
    assert_eq!(hot::find(&moved, &[named("g", 30, "b")]).len(), 1);
}

#[test]
fn the_ratchet_compares_callables_with_one_name_by_rank() {
    let base = [named("run", 20, "a"), named("run", 12, "a")];
    let with_simple = [named("run", 3, "a"), base[0].clone(), base[1].clone()];
    assert!(hot::find(&with_simple, &base).is_empty());
    let grown = [named("run", 13, "a"), named("run", 20, "a")];
    let hot = hot::find(&grown, &base);
    assert_eq!(
        hot.iter().map(|h| h.base_complexity).collect::<Vec<_>>(),
        [Some(12)]
    );
}

/// Metrics with these two values, from rule pack 1.
fn levels(erosion: f64, verbosity: f64) -> Metrics {
    Metrics {
        erosion,
        verbosity,
        rule_pack_version: 1,
        ..Metrics::default()
    }
}

/// The failures of a head at erosion 0.2 and verbosity 0.1.
fn verdict(extra: Value, base: Option<&Metrics>, hot: &[HotCallable]) -> Vec<String> {
    decide(&Input {
        config: &config("typescript", &["src/*.ts"], extra),
        config_path: Path::new("slop.config.json"),
        head: &levels(0.2, 0.1),
        base,
        hot,
    })
}

#[test]
fn the_verdict_stops_when_it_cannot_measure_the_change() {
    let delta = json!({"erosion": 0.01, "verbosity": 0.01});
    let base = levels(0.1, 0.1);
    assert!(verdict(json!({}), None, &[]).is_empty());
    for extra in [json!({"maxDelta": delta}), json!({"hotCallables": true})] {
        let failures = verdict(extra, None, &[]);
        assert!(failures[0].contains("--base was not given"), "{failures:?}");
    }
    let old = json!({
        "maxDelta": delta,
        "thresholds": {"erosion": 0.9, "verbosity": null},
        "calibratedAtRulePackVersion": 0,
    });
    let failures = verdict(old, Some(&base), &[]);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].contains("are from v0"), "{failures:?}");
}

#[test]
fn the_verdict_fails_each_broken_limit_and_no_improvement() {
    let delta = json!({"maxDelta": {"erosion": 0.01, "verbosity": 0.01}});
    let failures = verdict(delta.clone(), Some(&levels(0.1, 0.1)), &[]);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].starts_with("::error::erosion rose +0.1000"));
    assert!(verdict(delta, Some(&levels(0.9, 0.9)), &[]).is_empty());
    let levels = json!({"thresholds": {"erosion": 0.15, "verbosity": 0.5}});
    let failures = verdict(levels, None, &[]);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].starts_with("::error::erosion 0.2000 exceeds the threshold 0.15"));
    let grew = HotCallable {
        file: "a.ts".into(),
        line: 10,
        name: Some("f".into()),
        complexity: 12,
        base_complexity: Some(11),
    };
    let failures = verdict(json!({}), Some(&self::levels(0.2, 0.1)), &[grew]);
    assert!(failures[0].starts_with("::error file=a.ts,line=10::f grew from CC 11 to 12"));
}

#[test]
fn a_config_with_a_typo_is_an_error() {
    let limits = json!({"erosion": null, "verbosity": null});
    let bad = [
        ("a limit is absent", json!({"thresholds": {"erosion": 0.1}})),
        (
            "a limit is text",
            json!({"maxDelta": {"erosion": "0.1", "verbosity": null}}),
        ),
        ("an unknown key", json!({"hotcallables": true})),
        (
            "an unknown limit",
            json!({"maxDelta": {"erosion": 1, "verbosity": 1, "size": 1}}),
        ),
        ("no language", json!({"languages": {}})),
        (
            "an unknown language",
            json!({"languages": {"cobol": {"include": ["a"]}}}),
        ),
        (
            "nothing included",
            json!({"languages": {"swift": {"include": []}}}),
        ),
        (
            "an unknown file key",
            json!({"languages": {"swift": {"include": ["a"], "exlude": []}}}),
        ),
    ];
    for (name, extra) in bad {
        let text = config_json("typescript", &["a"], extra);
        assert!(Config::parse(&text).is_err(), "{name}");
    }
    let no_limits = json!({"languages": {"swift": {"include": ["a"]}}, "maxDelta": limits});
    assert!(Config::parse(&no_limits.to_string()).is_err());
    let comment = json!({"$comment": ["why"], "thresholds": {"erosion": 0.5, "verbosity": null}});
    assert_eq!(
        config("typescript", &["a"], comment).thresholds.erosion,
        Some(0.5)
    );
}

#[test]
fn an_unknown_flag_and_a_flag_with_no_value_are_errors() {
    assert!(parse(&["--bogus"]).is_err());
    assert!(parse(&["--base"]).is_err());
    assert!(parse(&["--base", ""]).is_err());
    assert!(parse(&["--report", "--base", "main"]).unwrap().report);
}

/// A diff that adds lines 1 to 12 of A, line 5 of B, and removes two lines of B.
const DIFF: &str = "diff --git a/A b/A
+++ b/A
@@ -0,0 +1,12 @@
+++ an added line that looks like a header
diff --git a/B b/B
+++ b/B
@@ -4 +5 @@
@@ -9,2 +10,0 @@";

/// One side of a clone.
fn side(file: &str, start: usize, end: usize) -> Side {
    Side {
        file: file.to_string(),
        start,
        end,
    }
}

#[test]
fn a_side_is_new_when_the_change_wrote_most_of_its_lines() {
    let added = added_lines(DIFF);
    assert_eq!(added.len(), 13);
    assert!(is_new(&side("A", 1, 10), &added));
    assert!(is_new(&side("A", 5, 14), &added));
    assert!(!is_new(&side("A", 6, 15), &added));
    assert!(!is_new(&side("B", 1, 10), &added));
}

#[test]
fn a_new_copied_block_fails_unless_it_has_a_waiver() {
    let added = added_lines(DIFF);
    let code = "out.push(x * 3);\n".repeat(13);
    let waived = format!("// slopgate-allow: a generated table\n{code}");
    let count = |clones: &[[Side; 2]], text: &str| {
        let found = findings(clones, &added, |_| text.to_string());
        found.len()
    };
    let new = [side("Old", 1, 10), side("A", 2, 11)];
    let old = [side("Old", 1, 10), side("B", 1, 10)];
    assert_eq!(count(&[new.clone(), old], &code), 1);
    assert_eq!(count(&[new], &waived), 0);
    let both_new = [side("A", 2, 11), side("A", 3, 12)];
    assert_eq!(count(&[both_new], &waived), 1);
}

#[test]
fn an_import_list_is_not_a_copied_block() {
    let imports: [&[&str]; 5] = [
        &[
            "import SwiftUI",
            "import a.b.C",
            "",
            "  Label,",
            "} from 'x';",
        ],
        &["import {", "  value,", "  other,", "} from 'x';"],
        &["  value,", "  other,", "  third,", "} from 'x';"],
        &["export type {", "  Value,", "  Other,", "} from 'x';"],
        &["use std::path::Path;", "pub(crate) mod a;", "fn b() {}"],
    ];
    for block in imports {
        assert!(is_import_block(block), "{block:?}");
    }
    let code: [&[&str]; 4] = [
        &["import SwiftUI", "let a = 1", "let b = 2"],
        &["import Foo", "const o = {", "  a,", "  b,", "  c,", "};"],
        &["export function f() {", "  a();", "  b();", "  c();", "}"],
        &["export const o = {", "  a,", "  b,", "  c,", "};"],
    ];
    for block in code {
        assert!(!is_import_block(block), "{block:?}");
    }
}

/// A temporary git repository with one TypeScript function and the tag `base`.
struct Repository(TempDir);

impl Repository {
    /// Makes the repository and its first commit. `pkg/` is a second package with its own config.
    fn new() -> Repository {
        let repository = Repository(TempDir::new().unwrap());
        let config = config_json(
            "typescript",
            &["src/**/*.ts"],
            json!({"hotCallables": true}),
        );
        repository.git(&["init", "--quiet"]);
        repository.write("slop.config.json", &config);
        repository.write("pkg/slop.config.json", &config);
        repository.write("pkg/src/one.ts", "export const one = 1;\n");
        repository.write(
            "src/route.ts",
            "export function route(a: number) {\n  return a;\n}\n",
        );
        repository.commit();
        repository.git(&["tag", "base"]);
        repository
    }

    /// The resolved path of the repository.
    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.0.path()).unwrap()
    }

    /// Runs git with a fixed identity, and without the hooks and the keys of the user.
    fn git(&self, args: &[&str]) {
        let mut all = vec!["-c", "user.name=test", "-c", "user.email=test@example.com"];
        all.extend([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ]);
        all.extend(args);
        git::git(&all, &self.root()).unwrap();
    }

    /// Writes one file.
    fn write(&self, file: &str, text: &str) {
        let path = self.0.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Commits each file.
    fn commit(&self) {
        self.git(&["add", "."]);
        self.git(&["commit", "--quiet", "-m", "change"]);
    }

    /// Runs the gate on a folder of the repository.
    fn gate(&self, folder: &str, flags: &[&str]) -> anyhow::Result<bool> {
        let root = self.root().join(folder);
        let mut all = vec!["--root", root.to_str().unwrap()];
        all.extend(flags);
        run(&all)
    }
}

/// A function with 11 decision points, so its complexity is 12.
fn complex() -> String {
    let branches: String = (1..=11)
        .map(|n| format!("  if (a === {n}) return {n};\n"))
        .collect();
    format!("export function route(a: number) {{\n{branches}  return 0;\n}}\n")
}

#[test]
fn the_gate_fails_a_function_that_became_complex() {
    let repository = Repository::new();
    assert!(repository.gate("", &["--base", "base"]).unwrap());
    repository.write("src/route.ts", &complex());
    repository.commit();
    assert!(!repository.gate("", &["--base", "base"]).unwrap());
    assert!(
        repository
            .gate("", &["--base", "base", "--report"])
            .unwrap()
    );
    assert!(!repository.gate("", &[]).unwrap());
    assert!(repository.gate("", &["--base", "no-such-ref"]).is_err());
    let waived = format!("// slopgate-allow: one arm for each value\n{}", complex());
    repository.write("src/route.ts", &waived);
    repository.commit();
    assert!(repository.gate("", &["--base", "base"]).unwrap());
}

#[test]
fn the_gate_fails_a_new_copied_block() {
    let repository = Repository::new();
    let body: String = (0..20)
        .map(|n| format!("  total += input.part{n} * rate.part{n};\n"))
        .collect();
    let function = |name: &str| {
        format!("export function {name}(total, input, rate) {{\n{body}  return total;\n}}\n")
    };
    repository.write("src/a.ts", &function("a"));
    repository.commit();
    repository.git(&["tag", "--force", "base"]);
    repository.write("src/b.ts", &function("a"));
    repository.commit();
    assert!(!repository.gate("", &["--base", "base"]).unwrap());
}

#[test]
fn the_base_is_measured_at_the_folder_of_the_root() {
    let repository = Repository::new();
    repository.write("src/route.ts", &complex());
    repository.commit();
    let root = repository.root().join("pkg");
    let config = Config::load(&root.join("slop.config.json")).unwrap();
    let run = measure_run(&config, &root, Some("base")).unwrap();
    let base = run.base.unwrap().metrics;
    assert_eq!((base.files, base.loc), (1, run.head.metrics.loc));
    let worktrees = git::git(&["worktree", "list"], &root).unwrap();
    assert_eq!(worktrees.lines().count(), 1);
}

#[test]
fn a_hidden_file_and_an_ignored_file_do_not_count() {
    let repository = Repository::new();
    repository.write(".gitignore", "src/out.ts\n");
    repository.write("src/out.ts", "export const a = 1;\n");
    repository.write("src/.hidden/b.ts", "export const b = 1;\n");
    repository.write("src/new.ts", "export const c = 1;\n");
    let config = config("typescript", &["src/**/*.ts"], json!({}));
    let files = measure(&config, &repository.root()).unwrap().files();
    assert_eq!(files, ["src/new.ts", "src/route.ts"]);
}
