---
name: flaky-test-fix
description: Find and repair the cause of a test that passes and fails on the same commit. Use it when a test passes on a second run, or when its result changes with the order or the load. It never adds a retry, a longer timeout or a skip.
metadata:
  author: Anubhav Sigdel
---

# Flaky test fix

A test that gives two results on one commit has an input that nobody controls. Find that input. The fault can be in the test or in the product, and a product fault is a real defect.

## Reproduce

1. Find the failed run and the passed run of the same commit. Save the two logs.
2. Run the test alone 100 times. Record the number of failures.
3. If it does not fail, run it after each other test of its file, then in a random order with a saved seed.
4. If it does not fail, run it with a busy processor and with one worker.
5. Stop and report when you cannot reproduce it. Add a log line for the input that you suspect. Do not guess a repair.

## Find the input

- **Time:** the test reads the real clock, the local time zone or the end of a day.
- **Order:** an earlier test left data, a global value or a file.
- **Race:** the test reads a result before the work is complete.
- **Random values:** the test makes data with no fixed seed.
- **Unsorted data:** the test expects an order that the code does not promise.
- **Shared resource:** two tests use the same port, folder, account or row.

## Repair

1. Give the test control of the input: a fixed clock, a fixed seed, its own data or an event to wait for.
2. When the product has the race, repair the product. Add a test that shows the race each time.
3. Search for the same pattern in the other tests. Repair each one, or add a lint rule that stops it.

## Proof

- Run the repaired test 100 times in the condition that made it fail. It must pass each time.
- Give the two failure counts in the pull request, for example "7 of 100 before, 0 of 100 after", with the Wilson 95% interval of each rate.
- Break the logic. The test must fail.
