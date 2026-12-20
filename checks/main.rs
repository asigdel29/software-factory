//! The checks of this repository, as one binary. CI, a contributor and a hook run the same code.
//!
//! The exit code is 0 for a pass, 1 for a failed check and 2 for an error. The command guard
//! blocks a command with an error, because a hook reads exit code 2 as "block".

mod evidence;
mod factory;
mod guard;
mod rule_tags;
mod slop;
#[cfg(test)]
mod tests;

use std::process::ExitCode;

use anyhow::Result;

/// The help text. It is the only copy of the command list.
const USAGE: &str = "\
factory-checks <command>

  slop [--root <dir>] [--config <file>] [--base <ref>] [--report] [--json] [--json-out <file>]
                         measure erosion and verbosity, and gate the change since <ref>
  evidence [<config>]    check a pull request body: BODY, LABELS and PATHS_FILE come from the
                         environment, and the default config is checks/pr-evidence.config.json
  rules <guide>...       check that each rule of a guide names its check or says [judgment]
  factory [<dir>]        validate a factory declaration (default: factory)
  guard                  read one hook payload on stdin, and block a command that only the owner runs
  guard --probe <file>   prove that the hooks of a settings file block a forbidden command

Exit codes: 0 pass, 1 a check failed, 2 an error, or a blocked command.";

/// Runs the command that `args` names. Returns true for a pass.
fn dispatch(args: &[&str]) -> Result<bool> {
    match args {
        ["slop", flags @ ..] => slop::run(flags),
        ["evidence"] => evidence::run("checks/pr-evidence.config.json"),
        ["evidence", config] => evidence::run(config),
        ["rules", guides @ ..] if !guides.is_empty() => rule_tags::run(guides),
        ["factory"] => factory::run("factory"),
        ["factory", root] => factory::run(root),
        ["guard"] => guard::run(std::io::stdin()),
        ["guard", "--probe", settings] => guard::probe(settings, guard::HOOK_TIME),
        ["--help" | "-h"] => {
            println!("{USAGE}");
            Ok(true)
        }
        _ => anyhow::bail!("unknown command\n\n{USAGE}"),
    }
}

/// Maps the result of the command to the exit code.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match dispatch(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("factory-checks: {error:#}");
            ExitCode::from(2)
        }
    }
}
