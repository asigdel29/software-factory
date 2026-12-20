---
name: change-report
description: Report what a change did, case by case, against the base. Use it when a pull request has evaluation results, or when someone must decide from them.
metadata:
  author: Anubhav Sigdel
---

# Change report

This report answers one question: what did the change do, measured against the base?

## Collect

1. Run the same cases on the base and on the change. The base is the merge base with the new cases and the new grader added.
2. Save the full conversation or the full output of each run. Read one line of the file before you start a paid run.
3. Record the commit of each side, the model, the date and the cost.

## Write

Use four parts:

1. **Results.** One row for each measurement: the base, the change, the difference, the 95% interval and the p value.
2. **Cases.** Each case with its input, its rule and each run on each side. Mark the cases that changed and the cases that still fail.
3. **Devices.** The screenshots or the recordings for each platform.
4. **Method.** How the runs worked, the limits of the result and the questions that stay open.

## Statistics

- Rates: the Wilson interval.
- Difference of two rates: the Newcombe interval and the Fisher exact test.
- Time and cost: the difference of the medians with a bootstrap interval, and the Mann-Whitney U test.

## Rules

- Show a case that you cannot compare as "Not comparable". Do not remove it.
- Never change a case, a grader or a limit to get a better number.
- Use test accounts and made-up data only.
- Put the link to the report in `## Test Evidence`.
