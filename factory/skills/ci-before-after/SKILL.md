---
name: ci-before-after
description: Prove that a CI change made CI faster and did not drop a test. Use it before a speed change for the baseline, and after it for the result. Use it before anyone says that CI is faster.
metadata:
  author: Anubhav Sigdel
---

# CI before and after

A speed claim needs three facts: the difference from the base, a 95% interval and the name of the test. This guide collects them. It also proves that the same tests ran.

## Before the change

1. Write the question in one sentence, for example "Does the cache make the test job faster?".
2. Choose one measurement: the wait, or the time of one job. Do not change it after you see the result.
3. Record the base: at least 20 finished runs of the same workflow on the base branch.
4. Save the list of test names from one base run. Save each skipped test in a separate list.

## After the change

1. Run the changed workflow at least 20 times on the same commit, or collect 20 runs after the merge.
2. Compare equal runs. Keep first runs with an empty cache apart from runs with a full cache.
3. Compare the two lists of test names. A missing name is a failed result, also when the job is faster.
4. Compare the two lists of skipped tests. A new skip is a failed result.

## Statistics

- Give the median of each side and the number of runs.
- Give the difference of the medians, with a 95% bootstrap interval from 10,000 samples and a fixed seed.
- Use a two-sided Mann-Whitney U test for the p value.
- When the interval contains zero, write "no measured difference". Do not write "faster".

## Report

Put this text in `## Test Evidence`:

```markdown
Job: <name>. Base: <n> runs, median <x> s. Change: <n> runs, median <y> s.
Difference: <y - x> s, 95% interval <low> to <high>, Mann-Whitney U p = <p>.
Tests: <n> names on each side, 0 missing, 0 new skips.
```
