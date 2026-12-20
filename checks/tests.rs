//! Tests of the small checks: the guard, the evidence check, the rule tags and the factory.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::evidence::{Config, Finding, PullRequest};
use crate::{evidence, factory, guard, rule_tags};

/// Commands that the guard allows.
const ALLOWED: [&str; 9] = [
    "git push origin feature-x",
    "git push -u origin feature-x",
    "git commit -m 'fix: typo'",
    "gh pr view 12",
    "gh pr create --draft --title x",
    "gh pr review 12 --comment -b 'one question'",
    "deploy up --environment staging",
    "deploy logs --environment production",
    "cloud --profile acme-prod storage list",
];

/// Commands that the guard blocks.
const BLOCKED: [&str; 13] = [
    "gh pr merge 12 --squash",
    "gh pr merge --auto",
    "gh pr review 12 --approve",
    "gh api repos/acme/app/pulls/12/merge -X PUT",
    "git push --force origin main",
    "git push -f",
    "git push --force-with-lease",
    "git push origin +main:main",
    "git commit --no-verify -m wip",
    "git push --no-verify origin feature-x",
    "deploy up --environment production",
    "deploy up --env=prod",
    "cloud --profile acme-prod storage rm file",
];

#[test]
fn the_guard_allows_safe_commands_and_blocks_the_others() {
    for command in ALLOWED {
        assert_eq!(guard::check(command), None, "{command}");
    }
    for command in BLOCKED {
        assert!(guard::check(command).is_some(), "{command}");
    }
}

#[test]
fn the_hook_fails_on_a_blocked_and_on_an_unreadable_command() {
    let hook = |payload: &str| guard::run(payload.as_bytes()).is_ok();
    assert!(hook(r#"{"tool_input": {"command": "git status"}}"#));
    assert!(!hook(r#"{"tool_input": {"command": "gh pr merge 12"}}"#));
    assert!(!hook(r#"{"tool_input": {}}"#));
    assert!(!hook("not json"));
}

#[test]
fn the_probe_passes_only_when_a_registered_hook_blocks() {
    let hook = json!({"command": "if grep -q 'gh pr merge'; then exit 2; fi"});
    let slow = json!({"command": "exec sleep 5"});
    let missing = json!({"command": "exit 2 # a wrong path blocks each command"});
    let settings = |matcher: &str, hooks: Value| json!({"hooks": {"PreToolUse": [{"matcher": matcher, "hooks": hooks}]}});
    let cases = [
        ("registered", settings("Bash", json!([hook])), true),
        ("all tools", settings("*", json!([hook])), true),
        ("one of two", settings("Edit|Bash", json!([hook])), true),
        ("after slow", settings("Bash", json!([slow, hook])), true),
        ("no hooks", json!({}), false),
        ("other tool", settings("Edit", json!([hook])), false),
        ("missing file", settings("Bash", json!([missing])), false),
    ];
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("settings.json");
    for (name, settings, expected) in cases {
        std::fs::write(&path, settings.to_string()).unwrap();
        let live = guard::probe(path.to_str().unwrap(), Duration::from_secs(2)).unwrap();
        assert_eq!(live, expected, "{name}");
    }
}

/// A config with one client folder, two sections and a limit of two files.
fn config() -> Config {
    Config {
        client_paths: vec!["apps/web/**".into()],
        required_sections: vec!["Why".into(), "Test Evidence".into()],
        max_files: 2,
    }
}

/// A pull request body with this text in its evidence section.
fn body(evidence: &str) -> String {
    format!("## Why\nA reason.\n\n## Test Evidence\n{evidence}\n\n## Notes\nx\n")
}

/// The findings of a pull request with this body, these labels and these changed files.
fn check(body: &str, labels: &[&str], paths: &[&str]) -> Vec<Finding> {
    let strings = |list: &[&str]| list.iter().map(|text| text.to_string()).collect();
    let pr = PullRequest {
        body: body.to_string(),
        labels: strings(labels),
        changed_paths: strings(paths),
    };
    evidence::findings(&pr, &config()).unwrap()
}

/// True when a client change with this evidence text passes.
fn shows(evidence: &str) -> bool {
    check(&body(evidence), &[], &["apps/web/page.tsx"]).is_empty()
}

#[test]
fn a_body_needs_each_section() {
    assert_eq!(
        check(&body("The tests pass."), &[], &["server/a.rs"]),
        vec![]
    );
    let found = check("## Why\n\n## What\nx\n", &[], &[]);
    assert!(matches!(found[..], [Finding::Error(_), Finding::Error(_)]));
}

#[test]
fn a_client_change_needs_an_image_or_a_recording() {
    let image = "![screen](https://x.test/a.png)";
    assert!(shows("![screen](https://x.test/a)"));
    assert!(shows("https://x.test/a.mp4?raw=1"));
    assert!(shows(&format!(
        "Press ` to open.\n\n{image}\n\nRun `cargo test`."
    )));
    assert!(shows(&format!("Press ` {image} then ``b``")));
    assert!(!shows("It works."));
    assert!(!shows("<img src=\"\">"));
    assert!(!shows("[a.png](https://x.test/run)"));
    assert_eq!(
        check(
            &body("No change."),
            &["no-visual-change"],
            &["apps/web/a.tsx"]
        ),
        vec![]
    );
    let outside = format!("{image}\n{}{image}\n", body("It works."));
    assert_eq!(check(&outside, &[], &["apps/web/a.tsx"]).len(), 1);
}

#[test]
fn an_image_that_a_person_cannot_see_does_not_count() {
    let image = "![screen](https://x.test/a.png)";
    let badge = "<!-- review-badge-begin -->\n<img src=\"https://x.test/b.svg\">\n<!-- review-badge-end -->";
    let hidden = [
        format!("`{image}`"),
        format!("```\n{image}\n```"),
        format!("<!-- {image} -->"),
        badge.to_string(),
        format!("Text.\n\n    {image}"),
    ];
    for hidden in hidden {
        assert!(!shows(&hidden), "{hidden}");
        assert!(shows(&format!("{hidden}\n\n{image}")), "{hidden}");
    }
    assert!(!shows(&format!("```\n{image}")));
    assert!(!shows(&format!("````\n```\n```\n{image}\n````")));
}

#[test]
fn too_many_files_is_a_warning() {
    let found = check(&body("ok"), &[], &["a", "b", "c"]);
    assert!(matches!(found[..], [Finding::Warning(_)]));
}

#[test]
fn a_section_stops_at_the_next_heading_of_the_same_level_or_higher() {
    let text = "## A\none\n### B\ntwo\n# C\nthree";
    assert_eq!(
        evidence::section(text, "A").as_deref(),
        Some("one\n### B\ntwo")
    );
    assert_eq!(evidence::section("## A\none", "B"), None);
    assert_eq!(
        evidence::section("## A\r\none\r\n", "A").as_deref(),
        Some("one")
    );
}

/// The findings of a guide. Each path in a tag exists, or none does.
fn tags(text: &str, exists: bool) -> Vec<String> {
    rule_tags::findings(&rule_tags::rule_items(text), |_| exists)
}

#[test]
fn each_rule_needs_one_tag() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        tags("- Do a. [judgment]\n- Do b. [check: a/b.rs]\n", true),
        none
    );
    assert_eq!(tags("- Do a.\n", true).len(), 1);
    assert_eq!(tags("1. Do a. [judgment] [check: a]\n", true).len(), 1);
    assert_eq!(
        tags("- Do a. [check: a/b.rs, lint]\n", false),
        ["1: [check: a/b.rs] names a path that does not exist"]
    );
    let text = "- Never push\n  to main. [judgment]\n```\n- Not a rule\n```\n";
    assert_eq!(tags(text, true), none);
    let text = "- Outside.\n\n## Rules\n\n- Inside.\n\n## Guides\n\n- Outside.\n";
    assert_eq!(
        tags(text, true),
        ["5: a rule needs one [check: ...] tag or one [judgment] tag"]
    );
}

/// A temporary copy of the factory that a test can break.
struct Copy(TempDir);

impl Copy {
    /// Copies factory/.
    fn new() -> Copy {
        let copy = Copy(TempDir::new().unwrap());
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("factory"),
            copy.0.path(),
        );
        copy
    }

    /// Replaces the first `old` text of one file.
    fn edit(&self, file: &str, old: &str, new: &str) {
        let path = self.0.path().join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(old), "{file} has no `{old}`");
        std::fs::write(path, text.replacen(old, new, 1)).unwrap();
    }

    /// Returns the errors of the copy.
    fn errors(&self) -> Vec<String> {
        factory::validate(self.0.path()).unwrap()
    }

    /// Fails when no error contains `text`.
    fn expect(&self, text: &str) {
        let errors = self.errors();
        let found = errors.iter().any(|error| error.contains(text));
        assert!(found, "no `{text}` in {errors:#?}");
    }
}

/// Copies each file of a folder.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_tree(&path, &target);
        } else {
            std::fs::copy(&path, target).unwrap();
        }
    }
}

#[test]
fn the_factory_of_this_repository_is_valid() {
    assert_eq!(Copy::new().errors(), Vec::<String>::new());
}

#[test]
fn a_factory_has_one_foreman_and_each_stage_file() {
    let copy = Copy::new();
    copy.edit(
        "workers/judge/worker.md",
        "workerRole: review",
        "workerRole: foreman",
    );
    copy.expect("exactly one foreman");
    std::fs::remove_file(copy.0.path().join("stages/verify.md")).unwrap();
    copy.expect("stages/verify.md does not exist");
}

#[test]
fn a_benchmark_lists_its_task_files_and_pins_a_full_commit() {
    let copy = Copy::new();
    let task = "benchmarks/example/tasks/slopgate-overload-rank.yaml";
    copy.edit(task, "@35684f4fd0", "@35684f4fd");
    copy.expect("tasks/slopgate-overload-rank.yaml");
    copy.edit(
        "benchmarks/example/suite.yaml",
        "  - slopgate-overload-rank\n",
        "  - other\n",
    );
    copy.expect("differs from task files");
}

#[test]
fn an_unknown_key_fails_and_an_extension_key_passes() {
    let copy = Copy::new();
    copy.edit("factory.yaml", "codeForges:", "owner: a\ncodeForges:");
    copy.expect("owner");
    copy.edit("factory.yaml", "owner: a\n", "x-owner: a\n");
    assert_eq!(copy.errors(), Vec::<String>::new());
}

#[test]
fn an_edge_to_an_unknown_stage_fails() {
    let copy = Copy::new();
    copy.edit(
        "factory.yaml",
        "      to: pull-request",
        "      to: deliver",
    );
    copy.expect("`deliver`");
}

#[test]
fn an_automation_needs_a_known_target_and_a_trigger() {
    let copy = Copy::new();
    let file = "automations/bug-report/automation.md";
    copy.edit(file, "worker: lead", "worker: nobody");
    copy.expect("unknown worker `nobody`");
    copy.edit(file, "worker: nobody", "worker: [lead]");
    copy.expect(r#"automation.md: /worker: ["lead"] is not of type "string""#);
    copy.edit(file, "worker: [lead]", "stage: intake");
    copy.expect("unknown stage `intake`");
    copy.edit(file, "triggers:", "x-triggers:");
    copy.expect(r#""triggers" is a required property"#);
}

#[test]
fn a_duplicate_yaml_key_is_an_error() {
    let copy = Copy::new();
    copy.edit(
        "factory.yaml",
        "workerDefaults:",
        "name: again\nworkerDefaults:",
    );
    assert!(factory::validate(copy.0.path()).is_err());
}
