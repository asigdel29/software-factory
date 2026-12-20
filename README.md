# Software factory

This repository shows how to build software with coding agents. One ticket becomes one pull request that is ready to merge. A person merges it.

It is based on what I learned as a software engineer who works with coding agents.

It holds the declaration of the factory, the checks that keep the code clean and the guides that agents read. The factory is declared in the [Open Factory Spec](https://github.com/warpdotdev/open-factory-spec) v0.2.0, and CI validates it. The repository names in it are examples.

Human author: Anubhav Sigdel.

## The flow

```text
request -> triage -> plan -> [ build -> verify -> review ] -> hand-over -> the owner merges
                                ^         |         |
                                +---------+---------+  a failure or a defect returns to build
```

| Role | Owns |
|---|---|
| Lead | Triage, the plan and the hand-over |
| Judge | One ticket and one pull request, and the check of each builder result |
| Builder | One leaf task: a scan, a test or an edit |
| Owner (a person) | The merge |

`factory/factory.yaml` declares the flow. `factory/stages/` has the instructions for each stage.

## The spec

[`SDLC.md`](SDLC.md) says how a repository must be built so that agents ship good changes without a person at each step. Each requirement names the check that enforces it, or says that a person decides. Start with the `repository-audit` guide.

## The four rules

1. **A correction becomes a check.** When an agent repeats a mistake, add a lint rule, a type or a test. Do not add one more line to a guide.
2. **Show it.** A change that a user can see has a screenshot or a recording in its test evidence.
3. **Delete the old pattern** when its check lands. Agents copy the examples that they find.
4. **Measure a speed claim.** Give the difference from the base, a 95% interval and the name of the test.

## The checks

The checks are one Rust binary. Its source is in `checks/`.

| Check | What it stops |
|---|---|
| `factory-checks slop` | A change that makes the code more complex or more repetitive than a typical human change does |
| `factory-checks slop` | A new function with more than 10 branches, and a new copied block of 10 or more lines |
| `factory-checks evidence` | A pull request with an empty section, or a visible change with no screenshot |
| `factory-checks rules` | A rule that names no check and does not say "judgment" |
| `factory-checks guard` | A merge, an approval, a force-push, a skipped hook or a write to production |
| `factory-checks factory` | A factory declaration that breaks the Open Factory Spec |

The engine of the slop gate is in `checks/slop/`. It measures the two metrics of [SlopCodeBench](https://arxiv.org/abs/2603.24755) in TypeScript, Swift, Kotlin and Rust:

- **Erosion** is the share of the complexity that is in functions with more than 10 branches.
- **Verbosity** is the share of the lines that are copied or that a slop rule flags.

## The guides

| Work | Guides in `factory/skills/` |
|---|---|
| Plan and write | `ticket-writing`, `writing-style`, `product-standup` |
| Prepare a repository | `repository-audit` |
| Keep the code clean | `codebase-simplify`, `rule-to-check`, `test-value-review` |
| Keep CI fast | `ci-wait-report`, `ci-before-after`, `ci-caching`, `ci-job-graph`, `pre-push-gate`, `slow-test-fix`, `flaky-test-fix` |
| Prove a change | `preview-test`, `release-test`, `change-report`, `blind-review` |
| Be found | `ai-search-check` |

## The templates

- `templates/feature-handoff.md`: the parent ticket of a new feature. It asks how the feature feels, what must always hold and which tests prove it.
- `templates/correction-ledger.md`: the list of repeated corrections and the check that stops each one.

## Use it in your repository

1. Install the checks: `cargo install --locked --git https://github.com/asigdel29/software-factory`.
2. Copy `slop.config.json` to the root of your repository. Set the languages and the globs.
3. Run `factory-checks slop --report` to see the numbers of today.
4. Add `factory-checks slop --base <base>` to CI.
5. Copy `checks/pr-evidence.config.json` and set your client paths. Copy the evidence step from `.github/workflows/ci.yml`.
6. Register `factory-checks guard` as a hook that runs before each shell command.
7. Copy `factory/`. Change the repository names and the model names, and run `factory-checks factory`.
8. Start your correction ledger from the template.

## License

The license is the [GNU Affero General Public License, version 3](LICENSE) (AGPL-3.0-only). If you change this software and let people use it through a network, you must offer them your source code. [`NOTICE.md`](NOTICE.md) lists the parts that have a different license.

## Limits

- No runtime executes `factory/factory.yaml` here. It declares the flow, and CI validates it.
- The command guard is a hook that you must register. Prove that it is live with `factory-checks guard --probe <settings file>`. It stops mistakes, not attacks.
- The secret scan in CI is gitleaks, which is not a Rust program. All other checks are Rust.
- The benchmark suite has one example task. This repository publishes no benchmark results.
