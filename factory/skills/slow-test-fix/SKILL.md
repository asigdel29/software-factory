---
name: slow-test-fix
description: Make a slow test suite faster and keep each test. Use it when the test job sets the CI wait, or when one part of a divided suite finishes long after the others.
metadata:
  author: Anubhav Sigdel
---

# Slow test fix

Each test stays, and each test still fails when its logic breaks. Only the time changes.

## Measure

1. Get a time for each test from the report of the test runner. Use three runs, and keep the median.
2. Sort the tests by time. Write the share of the total that the first 20 tests use.
3. Record the setup time apart from the test time. A slow suite with fast tests has a setup problem.

## Find the cause

Read the slow test and the code that it calls. Use the first row that applies.

| Cause | Change |
|---|---|
| It waits for a fixed time | Wait for the event, or give the test a clock that it controls |
| It starts a server or a database for each test | Start it one time for the file, and isolate the data of each test |
| It calls a real network service | Use a local fake that the contract test checks |
| It repeats the same large setup | Build the fixture one time, and make it read-only |
| It checks many inputs through the full app | Check the inputs on the function, and keep one test through the app |
| The product code is slow | Repair the product code, and keep the test as the proof |

## Divide the suite

Divide the suite across machines only after you repair the slowest tests. Give each part an equal amount of time, not an equal number of files. Make the parts again from new times each month.

## Do not

- Do not delete, skip or weaken a test to save time. Use `test-value-review` for a test that has no value.
- Do not mock the logic that the test must prove.

## Proof

Break the logic of each test that you changed. The test must fail. Then restore the logic, and use `ci-before-after` for the time and the test names.
