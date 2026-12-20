---
name: pre-push-gate
description: Find format, lint and type errors before a push, so that CI does not find them. Use it when pull requests need many CI runs for small errors, or when you add a local gate to a repository. Each CI check stays required.
metadata:
  author: Anubhav Sigdel
---

# Pre-push gate

CI is the authority. The local gate is an early copy of its fast part. It saves a CI run for each error that it finds first.

## Choose the checks

1. Read the last 30 failed CI runs. Write the first failed step of each one.
2. Select the steps that fail often and finish in less than one minute on a laptop.
3. Leave the slow steps in CI. A slow gate makes people skip it.

## Build the gate

1. Put the commands in one script. The hook and CI run the same script, so the two cannot differ.
2. Read the tool versions from one file for the hook and for CI.
3. Check only the changed files when the tool gives the same result for them. Run type checks on the full project.
4. Print the failed command and the command that repairs it.
5. Stop with a non-zero code when a tool is missing. A missing tool is not a pass.

## Rules

- Never use `--no-verify` to pass a failure. `factory-checks guard` blocks it.
- Never remove a check from CI because the gate runs it.
- The gate does not change files during a push. It tells the author to run the format command.
- Update a branch from its base only for a conflict, a failed check that the base repaired, or a merge rule. Each update starts CI again.

## Proof

Make one format error, one lint error and one type error. The gate must stop each one. After two weeks, compare the CI runs for each pull request with the number from before the gate, with a 95% interval.
