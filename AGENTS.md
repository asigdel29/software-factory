# Guide for this repository

This repository holds a software factory: its declaration, its checks and its guides.

## Rules

- Run `sh scripts/gate.sh <base>` before you push. [check: .github/workflows/ci.yml]
- Keep `factory/` valid against the Open Factory Spec. [check: checks/factory.rs]
- Keep each function at 10 branches or fewer, and add no copied block. [check: checks/slop/mod.rs]
- Give each rule of this section one tag. [check: checks/rule_tags.rs]
- Fill each section of the pull request body. [check: checks/evidence.rs]
- Do not write the name of a customer, a private repository or a private system. [judgment]
- The owner merges. Do not merge, approve or queue a pull request. [judgment]

## Guides

`SDLC.md` says what a repository must give to agents. The guides for each type of work are in `factory/skills/`.
