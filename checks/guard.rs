//! Command guard: blocks the shell commands that only the owner can approve.
//!
//! Register `factory-checks guard` as a hook that runs before each shell command. It reads the
//! JSON of the hook on stdin (`{"tool_input": {"command": "..."}}`).
//!
//! This guard stops mistakes. It is not a security boundary: a script or an alias can hide a
//! command. Use branch protection and read-only credentials as the real limit.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde_json::{Value, json};

/// The time that the probe gives to one hook.
pub(crate) const HOOK_TIME: Duration = Duration::from_secs(10);

/// The reason of the rule that has an exception for a read command.
const PRODUCTION: &str = "production is read-only; use staging";

/// Each rule is the pattern that blocks a command and the reason that the caller reads.
static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [
        (
            r"\bgh\s+pr\s+merge\b|\bgh\s+api\s+\S*/merge\b",
            "only the owner merges a pull request",
        ),
        (
            r"\bgh\s+pr\s+review\b[^\n]*(--approve\b|\s-a\b)",
            "only the owner approves a pull request",
        ),
        (
            r"\bgit\s+push\b[^\n]*(\s--force(-with-lease)?\b|\s-f\b|\s\+\S+)",
            "do not rewrite a pushed branch; add a new commit",
        ),
        (
            r"\bgit\s+(commit|push)\b[^\n]*\s--no-verify\b",
            "do not skip the hooks; fix the failure",
        ),
        (
            r"(--environment|--env|--profile|-e)[=\s]+\S*prod(uction)?\b",
            PRODUCTION,
        ),
    ]
    .map(|(pattern, reason)| (Regex::new(pattern).expect("a valid pattern"), reason))
    .to_vec()
});

/// The read commands that can run against production.
static PRODUCTION_READ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(logs|status|describe|list|get)\b").expect("a valid pattern"));

/// Returns the reason to block `command`, or `None` to allow it.
pub(crate) fn check(command: &str) -> Option<&'static str> {
    let is_read = PRODUCTION_READ.is_match(command);
    RULES
        .iter()
        .filter(|(_, reason)| !(*reason == PRODUCTION && is_read))
        .find(|(pattern, _)| pattern.is_match(command))
        .map(|(_, reason)| *reason)
}

/// Reads one hook payload. A blocked command and a payload with no command are errors, so the
/// guard stops a command that it cannot read.
pub(crate) fn run(payload: impl Read) -> Result<bool> {
    let payload: Value =
        serde_json::from_reader(payload).context("guard: the payload is not JSON")?;
    let command = payload["tool_input"]["command"]
        .as_str()
        .context("guard: the hook payload has no command")?;
    match check(command) {
        Some(reason) => bail!("guard: {reason}"),
        None => Ok(true),
    }
}

/// Returns the commands that the agent runs before a shell command, from its settings.
fn shell_hooks(settings: &Value) -> Vec<&str> {
    let is_shell = |group: &&Value| match group["matcher"].as_str() {
        None | Some("" | "*") => true,
        Some(matcher) => {
            Regex::new(&format!("^(?:{matcher})$")).is_ok_and(|pattern| pattern.is_match("Bash"))
        }
    };
    let groups = settings["hooks"]["PreToolUse"].as_array();
    groups
        .into_iter()
        .flatten()
        .filter(is_shell)
        .flat_map(|group| group["hooks"].as_array().into_iter().flatten())
        .filter_map(|hook| hook["command"].as_str())
        .collect()
}

/// Runs one hook with the payload of `command`. Returns its exit code, or `None` when it is slow.
fn exit_code(hook: &str, command: &str, limit: Duration) -> Result<Option<i32>> {
    let mut child = Command::new("sh")
        .args(["-c", hook])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let payload = json!({"tool_name": "Bash", "tool_input": {"command": command}}).to_string();
    // A hook can exit before it reads its input. Its exit code is then the answer.
    let _ = child
        .stdin
        .take()
        .context("no stdin")?
        .write_all(payload.as_bytes());
    let start = Instant::now();
    while start.elapsed() < limit {
        if let Some(status) = child.try_wait()? {
            return Ok(status.code());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.kill()?;
    child.wait()?;
    Ok(None)
}

/// Returns true when a registered hook blocks a merge and allows a read.
///
/// The read matters: a hook with a wrong path can also exit 2, and it then blocks each command.
pub(crate) fn probe(settings_path: &str, limit: Duration) -> Result<bool> {
    let text = std::fs::read_to_string(settings_path).with_context(|| settings_path.to_string())?;
    let settings: Value = serde_json::from_str(&text).with_context(|| settings_path.to_string())?;
    let hooks = shell_hooks(&settings);
    for hook in &hooks {
        if exit_code(hook, "gh pr merge 1", limit)? == Some(2)
            && exit_code(hook, "git status", limit)? == Some(0)
        {
            println!("guard: live, `{hook}` blocked the probe");
            return Ok(true);
        }
    }
    eprintln!(
        "guard: NOT live, {} shell hook(s) ran and none blocked the probe",
        hooks.len()
    );
    Ok(false)
}
