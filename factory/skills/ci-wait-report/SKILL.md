---
name: ci-wait-report
description: Find where a pull request waits in CI, and rank each cause by the minutes it costs. Use it when CI is slow or expensive and nobody knows why. Read-only.
metadata:
  author: Anubhav Sigdel
---

# CI wait report

This guide finds the causes of a slow CI before anyone changes a workflow. It reads runs. It does not edit a file, start a run or cancel a run.

## Terms

- **Wait:** the time from the push to the last required check. This is the time that an author loses.
- **Runner time:** the sum of the time of each job. This is the time that you pay for.
- **Longest path:** the chain of jobs that sets the wait. A faster job outside this chain does not change the wait.

## Steps

1. List the required checks of the base branch. Only these checks can block a merge.
2. Collect the last 50 finished pull request runs. Keep failed runs in a separate list.
3. For each run, record the queue time, the start and the end of each job, and the result.
4. Find the longest path of each run. Count how often each job is on it.
5. Divide the time of each job on the longest path into four parts: queue, setup, work and upload.
6. For each cause, estimate the maximum saving: the wait if that part takes zero seconds.
7. Multiply the maximum saving by the number of runs each day. Sort the causes by this number.

## Report

Write one table. Each row has the cause, the job, the median wait, the maximum saving for each run and the minutes for each day.

- Show the number of runs and the dates of the sample.
- Write "estimate" next to each number that you did not measure.
- Name the causes that you could not measure, and say why.

## Next step

Give the owner the table, and recommend one cause to fix first. Then use the guide for that cause: `ci-caching`, `ci-job-graph`, `slow-test-fix` or `flaky-test-fix`. Use `ci-before-after` to prove the result.
