---
name: ci-job-graph
description: Make the shape of a CI workflow simpler and shorter. Use it when jobs repeat the same setup or wait for jobs that they do not need. Use it also when a required check never reports.
metadata:
  author: Anubhav Sigdel
---

# CI job graph

A job has a fixed cost: the queue, the checkout and the setup. A good graph pays this cost only when a separate job makes the wait shorter or when the job needs a different machine.

## Draw the graph

1. Write each job with its median setup time and its median work time.
2. Draw an arrow for each `needs` entry. Write what the later job reads from the earlier job.
3. Mark each required check.

## Change the graph

Make one change in each pull request.

- **Remove an arrow** when the later job reads nothing from the earlier job. Order alone is not a reason to wait.
- **Join two jobs** when the setup of each one is longer than its work, and they use the same machine.
- **Divide a job** when its work is much longer than its setup and the parts do not depend on each other.
- **Install a tool as a pinned binary** when a job compiles the same tool on each run.
- **Cancel the old run** of a pull request when a new push arrives. Never cancel a run of the base branch, a release or a deploy.

## Required checks

A required check must report on each pull request. A workflow that a path filter skips does not report, and the pull request waits with no end.

1. Start the workflow on each pull request.
2. Decide inside the workflow which jobs have work.
3. Add one last job that always runs. It fails when a job failed or was cancelled, and it accepts a skipped job.
4. Make that last job the required check.

Test the last job with one failed job, one cancelled job and one skipped job before you trust it.

## Proof

Run the new graph on a change that must fail. It must fail. Then use `ci-before-after` for the time and the test names.
