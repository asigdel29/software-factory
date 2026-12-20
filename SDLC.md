# Agent SDLC spec

Version 0.1, draft. This spec says how a repository must be built so that coding agents ship good changes without a person at each step.

Engineering judgment belongs in the repository, not in the review. An agent copies the code that it finds, believes the checks that run and forgets the comment of last week.

`factory/factory.yaml` declares who does each stage. This page declares what the repository must give them. Each list item below is one requirement. Its tag names the check that enforces it, or says that a person decides.

## Terms

| Term | Meaning |
|---|---|
| Correction | A change that a person or a reviewer asks an agent to make |
| Check | A type, a lint rule, a test, a CI job or a hook that fails without a person |
| Evidence | An artifact that a reviewer can open and that shows the changed behavior |
| Control | A check that stops an unsafe action, for example a merge or a write to production |
| Probe | A run that tries the forbidden action and shows that the control stops it |

## 1. Put each rule at the strongest layer

| Layer | What it is | Why it is stronger than the next one |
|---|---|---|
| 1 | Architecture, types and APIs | The wrong code is hard to write |
| 2 | Lint rules, tests and CI gates | The wrong code fails each time |
| 3 | Guides for agents | An agent reads them, and can ignore them |
| 4 | Review comments | They help one time, for one change |

- 1.1 Give each rule of a guide one tag. [check: checks/rule_tags.rs]
- 1.2 When a correction occurs again, move it to layer 1 or layer 2. Add it to the correction ledger. [judgment]
- 1.3 Land a new check with zero violations and zero suppressions. Put a large cleanup in earlier changes. [judgment]
- 1.4 Compare each ratchet with the merge base, so that no change can raise its own limit. [check: checks/slop/git.rs]
- 1.5 Test each check with a bad example that occurred, and with a correct one. [judgment]

## 2. Keep the code a good example

- 2.1 For each agent mistake, find the code that the agent read. Repair that code before you change a guide. [judgment]
- 2.2 Delete the old pattern in the change that adds its replacement. [judgment]
- 2.3 Make the safe case the default of an API. The short call must be the correct call. [judgment]
- 2.4 Give each new helper a caller in production code in the same change. [judgment]
- 2.5 Add no copied block of 10 or more lines. [check: checks/slop/clones.rs]

## 3. Prove each change

Name the evidence before the first edit. "The unit tests passed" is not evidence of a changed behavior.

| Type of change | Evidence |
|---|---|
| Screen or user flow | A screenshot or a recording of the changed state, on each platform |
| Speed | The difference from the base with a 95% interval, and the name of the test |
| Parser, compiler or data pipeline | The input and output files of the case, before and after |
| API or background job | The request, the response and the rows or events that it made |
| Distributed service | The telemetry query and its result after the deploy |
| Control | The output of the probe |

- 3.1 Put the evidence in the pull request, as an image or a link that a reviewer can open. [check: checks/evidence.rs]
- 3.2 Write the necessary evidence in the plan, before the build stage. [judgment]
- 3.3 Keep one feature map. Each row gives a feature, the command that opens it and the command that records it. [judgment]
- 3.4 Make CI fail when a feature flag or a screen has no row in the feature map. [judgment]
- 3.5 Make a launch tool fail on an unknown name. A silent default shows the wrong screen. [judgment]
- 3.6 Test each new verification tool with an agent that has no earlier context. It must reach the changed behavior, not a screen near it. [judgment]

## 4. Model the flows that unit tests miss

Use a model when the order of events decides the result: sign-out, account deletion, payment, sync, delivery and retry. Do not use one for a form, a list or a simple read.

- 4.1 Start with a property test. It sends random event orders to the real code and to a small model, then compares the two. [judgment]
- 4.2 Import the production code in the test. A model that tests only its own copy proves nothing. [judgment]
- 4.3 Use a model checker, for example TLA+ or P, when two or more processes share the state. [judgment]
- 4.4 Write each invariant as one sentence that a user can understand. Put the sentence in the test name. [judgment]
- 4.5 Draw the states from the view of the user. Put the diagram next to the evidence. [judgment]

## 5. Keep only the guide text that works

- 5.1 Delete a rule that a check enforces, or make it one line that names the check. [judgment]
- 5.2 Make sure that each path in a tag exists. [check: checks/rule_tags.rs]
- 5.3 Test an expensive section with the `rule-to-check` guide: the same tasks, with the section and without it. [judgment]
- 5.4 Delete the section when the 95% interval shows no gain. Keep a safety rule until a control replaces it. [judgment]

## 6. Make each control live

A control in a repository stops nothing until a machine loads it. A closed ticket is not proof.

- 6.1 Probe the command guard on each machine that runs agents: `factory-checks guard --probe <settings file>`. [check: checks/guard.rs]
- 6.2 Close the ticket of a control only with the output of its probe. [judgment]
- 6.3 Make the build and the tests required checks of the default branch. A check that is green but not required is a habit. [judgment]
- 6.4 Keep each scheduled check green, or delete it. Nobody reads a check that always fails. [judgment]
- 6.5 Give each repository that can move money or user data a CI gate and a protected branch before agents work in it. [judgment]

## 7. Feed each failure back

```text
report -> reproduce -> fix -> evidence -> the owner merges -> check after release
   ^                                                                |
   +---- ledger row -> better API, check or tool <- repeated cause -+
```

`factory/automations/bug-report/automation.md` declares the start of this loop.

| Level | What agents do | Go to the next level when |
|---|---|---|
| 0 | Reproduce the report and give the evidence to an engineer | 10 reports in sequence have the correct cause |
| 1 | Also propose the fix as a pull request | 10 fixes in sequence merge with no change of approach |
| 2 | Also own one low-risk tool, from the ticket to the check after release | The owner decides |

The limits of 10 are a start value. Change them when you have data. Go back one level after a wrong cause or a revert. The owner merges at each level.

- 7.1 Reproduce a defect before you change code. When you cannot reproduce it, report what you tried. [judgment]
- 7.2 After the release, run the query that showed the defect. Put the result in the ticket. [judgment]
- 7.3 Read the ledger each week. Make one check for the row that occurred most. [judgment]

## How to adopt it

| Order | Do | Section |
|---|---|---|
| 1 | Run the `repository-audit` guide on the repository | All |
| 2 | Make the controls live | 6 |
| 3 | Write the feature map row of the feature that changes most | 3 |
| 4 | Turn the most frequent correction into a check | 1 |
| 5 | Start the loop at level 0 | 7 |
