---
name: repository-audit
description: Audit a repository against the agent SDLC spec, and rank the changes that help the next agent most. Use it before agents start work in a repository, or when people must correct the same agent mistakes again and again. It changes nothing.
metadata:
  author: Anubhav Sigdel
---

# Repository audit

This audit finds why agents fail in one repository. It reads the code, the history and the live settings. It changes nothing. The requirements are in `SDLC.md`.

## Rules of evidence

- Give a path, a count, a commit or a pull request for each claim.
- Mark each claim that you did not check as "inferred".
- Before you write that something does not exist, search for it under other names.
- Do not trust a closed ticket. Find the check in the code, then find where CI or a hook runs it.

## 1. Controls

1. Probe the command guard on the machine that runs the agents.
2. List the required checks of the default branch. Compare them with the checks that run.
3. List each repository that has no CI gate or no protected branch.

## 2. Code that agents copy

1. Count the suppressions of the lint tool, the compiler and the type checker. Give the folders that have the most.
2. For each type of suppression, find the ratchet or the ban that stops new ones.
3. List the reverts, and the fixes that repair a change less than seven days old.
4. For the three to five best cases, read the files that the author had near the change. Name the pattern that misled the author.

## 3. Review comments

1. Read the first comment of each review thread on the last 60 merged pull requests.
2. Put the comments in groups by cause. Count the pull requests in each group, not the comments.
3. For each group with three or more pull requests, name the check that can stop it.

## 4. Hands and eyes

1. Start the product as a new contributor, with only the repository as help.
2. Open the feature that changes most. Record the commands that you used and the point where you stopped.
3. Read the test evidence of eight merged pull requests. Count the ones that show the changed behavior.

## 5. Flows that need a model

1. List the flows where the order of events decides the result.
2. Find the flow with the most repeated race, retry and stale-state defects.
3. Write its states, its events and three invariants. Keep simple screens out of the list.

## 6. Guides

1. Make sure that each path and each command in the guides exists.
2. List the rules that a check already enforces, and the rules that contradict each other.
3. Choose one to three expensive rules for a test with and without the rule (`rule-to-check`).

## Report

1. Give three to five tasks, in the order of leverage against effort.
2. For each task, name the evidence that will prove it.
3. Ask the owner which task to start. Do not start before the answer.
