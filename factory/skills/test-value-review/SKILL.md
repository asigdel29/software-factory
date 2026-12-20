---
name: test-value-review
description: Review a test suite and remove the tests that cannot find a defect. Use it when tests fail on each refactor but not on real defects, or when a suite grows and nobody trusts it.
metadata:
  author: Anubhav Sigdel
---

# Test value review

A test has value when a probable defect makes it fail. A test that no defect can fail, or that fails when nothing is wrong, has a cost and no value.

## Examine each test

Ask these questions in order. Stop at the first "no".

1. Does the test run product code? A test of a mock, a constant or the language itself does not.
2. Can you name the defect that it finds? Write the defect in one sentence.
3. Does it fail when you put that defect in the code? Change the code, run the test and restore the code.
4. Does it pass after a refactor that keeps the behaviour? A test of private calls or exact markup does not.
5. Is it the only test that finds this defect? Compare it with the tests of the same function.

## Decide

| Answer | Action |
|---|---|
| "No" to 1 or 2 | Delete the test |
| "No" to 3 | Repair the assertion, or delete the test when another test finds the defect |
| "No" to 4 | Test the result that a caller sees, not the method |
| "No" to 5 | Keep the clearer test |
| "Yes" to each one | Keep the test |

## Never delete

- A test that a past defect or an incident caused. Its name or its history tells you.
- A test of money, access, privacy or data loss.
- A test that fails now. Find the reason first.
- A test that you do not understand. Ask its owner.

## Proof

1. Put the deletions in a pull request with no product change.
2. Give one line for each deleted test: its name, the question that it failed and the test that remains.
3. Give the coverage before and after. Explain each line that has no coverage now.
4. Put five defects in the code near the deleted tests. The suite must find each one that it found before.
