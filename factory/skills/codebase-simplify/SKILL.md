---
name: codebase-simplify
description: Make a codebase easier to change safely. Use it when a small change needs many files, or when the same rule is in many places.
metadata:
  author: Anubhav Sigdel
---

# Codebase simplify

The goal is a small reading cost: to change one behaviour, a person reads few files and finds one owner. This guide changes the structure and keeps the behaviour.

## Find the cost

1. Take the last 20 merged changes. Write the number of files that each one changed for one behaviour.
2. Find the files that change together in many of them. They probably hold one rule in two places.
3. Run `factory-checks slop --report`. Read the functions at the top of the complexity list.
4. Search for each important rule, for example a limit, a price or a permission. Write each place that holds it.
5. Make a list of problems. Sort it by how often a change touches the problem, not by how bad the code looks.

## Protect the behaviour

1. Make sure that tests cover the code before you move it. Add tests of the present behaviour when they are absent.
2. Record the gate result, the build size and the time of the main test.
3. Agree the scope with the owner. Leave the code that nobody changes.

## Change the structure

Do these in order. Each one is a separate pull request.

1. **Delete** the code that nothing calls, the flags that are always on and the options that nobody sets.
2. **Join** each rule that has two or more copies. Give it one owner, and make each caller use it.
3. **Divide** a function that has more than 10 branches. Put each decision in a function with a precise name.
4. **Move** code next to the code that changes with it.
5. **Make invalid states impossible** with types, and then delete the checks that the types replace.
6. **Add a check** that stops the old structure. Without a check, the old structure returns.

Do not add a layer, a framework or a pattern for a future need. Do not mix a structure change with a behaviour change.

## Proof

- The tests from before the change pass with no edit to their assertions.
- The slop gate passes against the merge base, and each metric is equal or lower.
- Make one real change from the list of 20 again. Give the number of files before and after.
