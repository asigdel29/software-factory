---
name: rule-to-check
description: Turn the written rules for coding agents into checks, and delete the text that has no effect. Use it when a guide such as AGENTS.md grows, or when agents repeat a mistake that the guide forbids.
metadata:
  author: Anubhav Sigdel
---

# Rule to check

An agent reads each line of a guide on each task, and the line can still fail to change the result. A check costs nothing until someone breaks the rule, and it fails each time. Use a check when a check is possible.

## Sort the rules

Put one tag at the end of each rule of the guide. `factory-checks rules` fails a rule without a tag.

- `[check: <name or path>]`: a machine stops the mistake now.
- `[judgment]`: no machine can see the mistake. A reviewer decides.

A rule that a machine can stop, but does not stop yet, gets a row with the status `gap` in the correction ledger.

## Make the check

Use the first option that can stop the mistake:

1. A type or an API that makes the mistake impossible.
2. A rule of the lint tool that the repository has.
3. A test that reads the source files.
4. A CI job that reads the pull request.
5. A hook that blocks the command.

For each check:

1. Write the failure text as an instruction. The agent reads it at the moment of the mistake.
2. Test the check with one correct example and one incorrect example.
3. Run it on the full repository, and repair or record each old violation.
4. Delete the old pattern from the code. Agents copy the examples that they find.
5. Delete the sentence from the guide, or make it one line with the `[check: ...]` tag.

## Test the text that stays

Compare the guide with and without one section on the same tasks.

1. Choose 10 or more real tasks that the section must help.
2. Run each task with the section and without it, with the same model and the same starting commit.
3. Hide the names of the two sides from the person or the model that scores.
4. Give the difference in the pass rate with its 95% interval.
5. Delete the section when the interval shows no gain. Keep a safety rule also when it shows no gain.

Save the full conversation of each run. A summary cannot show why a section had no effect.
