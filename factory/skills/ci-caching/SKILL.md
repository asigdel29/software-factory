---
name: ci-caching
description: Fix a CI cache that never hits, or that costs more time than it saves. Use it when each run installs the same dependencies again, or when a restore step is slow.
metadata:
  author: Anubhav Sigdel
---

# CI caching

A cache is correct when a run with the cache gives the same result as a run without it. A cache is useful when the restore takes less time than the work that it replaces. Check the two conditions in that order.

## Find the fault

1. Read the log of the restore step in two runs: one on the base branch and one on a pull request.
2. Write down the key that each run asked for and the key that each run got.
3. Use this table to find the cause.

| What the log shows | Probable cause |
|---|---|
| The key is different on each run | The key contains a date, a run number, a commit or a generated file |
| The key is the same, and there is no entry | No run on the base branch saved it, or the storage limit removed it |
| The entry exists, and the tool installs again | The path is not the path that the tool reads |
| The restore is slower than the install | The entry is too large, or the install is already fast |

## Fix it

1. Make the key from the inputs only: the operating system, the architecture, the tool version and the lockfile.
2. Save from the base branch. A pull request can read that entry, but other pull requests cannot read an entry that a pull request saved.
3. Store the download folder of the tool, not the installed tree, unless you measured that the installed tree is faster.
4. Add a version number to the key. Increase it when you must discard each old entry.
5. Delete a cache that does not save time. A removed step has no cost.

## Safety

- Never put a secret, a token or a signed file in a cache.
- Do not let a run from a fork write an entry that a trusted run reads.
- Do not cache test results unless the key contains each input of the test.

## Proof

Run the workflow once with an empty cache and once with a full cache. The two runs must give the same test names and the same results. Then use `ci-before-after` for the time.
