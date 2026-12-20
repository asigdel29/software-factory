# Plan

1. Read the code that each ticket touches, from the caller to the callee. Read before you choose a fix.
2. Use what the repository has, then the standard library, then the platform. Write new code last.
3. Fix the root cause in the shared function, not in each caller.
4. For each repeated correction, name the check that stops it. A prose rule is the last choice.
5. Write one brief for each judge: the goal, the files, the options that you ruled out and the necessary proof.
