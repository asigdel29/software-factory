//! Git: the merge base of a change, and a temporary checkout of it.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use tempfile::TempDir;

/// Runs git in `dir` and returns its exit code, its output and its errors.
fn output(args: &[&str], dir: &Path) -> Result<(Option<i32>, String, String)> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .context("could not run git")?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim_end().to_string();
    let code = output.status.code();
    Ok((code, text(&output.stdout), text(&output.stderr)))
}

/// Runs git in `dir` and returns its output. A failure is an error with the message of git.
pub(crate) fn git(args: &[&str], dir: &Path) -> Result<String> {
    match output(args, dir)? {
        (Some(0), stdout, _) => Ok(stdout),
        (code, _, stderr) => bail!("git {} failed ({code:?}): {stderr}", args.join(" ")),
    }
}

/// Returns the commit to compare a change with: the merge base, not the tip of the base branch.
///
/// A shallow clone of a merge commit has too little history to find the merge base. There, the
/// reference itself is the merge base, so the gate uses it and prints a warning.
pub(crate) fn resolve_base(reference: &str, root: &Path) -> Result<String> {
    match output(&["merge-base", "HEAD", reference], root)? {
        (Some(0), base, _) => Ok(base),
        (Some(1), _, _) => {
            println!(
                "::warning::no merge base of HEAD and {reference} in this clone, so {reference} \
                 is the base. If that is wrong, fetch more history."
            );
            git(&["rev-parse", reference], root)
        }
        (code, _, stderr) => bail!("git merge-base failed ({code:?}): {stderr}"),
    }
}

/// A temporary checkout of one commit. It never changes the files of the caller.
pub(crate) struct Worktree {
    /// The repository that owns the worktree.
    repository: PathBuf,
    /// The folder of the checkout. Its drop deletes the files.
    dir: TempDir,
    /// The folder in the checkout that matches the measured folder.
    root: PathBuf,
}

impl Worktree {
    /// Checks out `commit` of the repository that contains `root`.
    pub(crate) fn new(commit: &str, root: &Path) -> Result<Worktree> {
        let dir = tempfile::Builder::new().prefix("slop-base-").tempdir()?;
        // The analysers report resolved paths, and /var is a link on macOS.
        let checkout = std::fs::canonicalize(dir.path())?;
        let path = checkout.to_str().context("the path is not UTF-8")?;
        git(
            &["worktree", "add", "--detach", "--quiet", path, commit],
            root,
        )?;
        let prefix = git(&["rev-parse", "--show-prefix"], root)?;
        Ok(Worktree {
            repository: root.to_path_buf(),
            root: checkout.join(prefix.trim_end_matches('/')),
            dir,
        })
    }

    /// Returns the folder to measure.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }
}

impl Drop for Worktree {
    /// Removes the worktree from the list of git. A failure here does not change the result.
    fn drop(&mut self) {
        let path = self.dir.path().to_string_lossy().into_owned();
        let args = ["worktree", "remove", "--force", &path];
        let _ = output(&args, &self.repository);
    }
}
