---
name: anti-slop
description: Scores one finished pull request against five criteria. Deterministic checks run first; this rubric covers what they cannot see.
scopeMode: task
labels:
  - value: clean
    score: 1.0
    description: All five criteria hold.
  - value: one-miss
    score: 0.5
    description: One criterion fails.
  - value: slop
    score: 0.0
    description: Two or more criteria fail.
passingScore: 1.0
samplingRate: 100
---
# Anti-slop rubric

Score the full diff of the pull request, its tests and its body. Read the CI result first. The slop
gate and the evidence check already ran. A red deterministic check is a failed criterion. Do not
score it again from the diff.

Check each criterion. Give the file and the line for each failure.

1. **No dead code.** The diff adds no function, branch, flag, parameter or file that nothing calls
   or reads. It leaves no commented-out code.
2. **No duplicate helper.** The diff adds no helper that the repository already has under a
   different name. It adds no near-copy of a block that a shared function can hold. Search the
   repository for the purpose of the helper before you pass this criterion.
3. **No abstraction that nobody asked for.** The diff has no interface with one implementation, no
   config for a value that never changes and no layer for a possible future need.
4. **A test for new logic.** Each new branch, loop, parser or rule has a test that fails when the
   logic breaks. A pure move or a rename needs no new test.
5. **Evidence.** A client-visible change has a screenshot or a screen recording in
   `## Test Evidence`. A speed claim gives the difference from the base with a 95% interval, and it
   names the test.

A file header and doc comments are required, not slop. A comment that excuses a workaround counts
against criterion 1.

Return `clean`, `one-miss` or `slop`, and the list of failures.
