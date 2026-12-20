# Correction ledger

When an agent repeats a mistake, make a check, not one more line of prose. This page lists each correction that agents needed two or more times, and the check that stops it now.

## How to use it

1. Before you add a rule to a guide, find its row here.
2. If the row has a check, do not add the rule. The failure text of the check teaches it.
3. If the row has no check, make the check first. Use `judgment` only when no check can see the mistake.
4. When an agent repeats a new mistake, add a row.

## Status words

- `enforced`: the check runs now, in CI or in a hook. A probe showed that it stops the mistake.
- `gap`: no check yet. The row names the ticket.
- `judgment`: no check can see it. A person decides.

## Example rows

| # | Correction | Check | Status |
|---|---|---|---|
| 1 | A new function with more than 10 branches, or a complex function that got more branches | `factory-checks slop` | enforced |
| 2 | A new copied block | `factory-checks slop` | enforced |
| 3 | A client-visible change with no screenshot or recording | `factory-checks evidence` | enforced |
| 4 | A prose rule where a check is possible | `factory-checks rules` | enforced |
| 5 | A merge, an approval or a force-push without the owner | `factory-checks guard` as a hook | enforced |
| 6 | The real clock in a test | Your ticket for a lint rule | gap |
| 7 | A product decision that changed two times | None. The owner decides. | judgment |
