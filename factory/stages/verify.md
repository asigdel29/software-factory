# Verify

1. Run the repository gate with the same commands as CI.
2. Run the slop gate against the merge base: `factory-checks slop --base <base>`.
3. For a client-visible change, record a screenshot or a screen recording on each platform.
4. Give each speed result as a difference from the base, with a 95% interval, and name the test.
5. Return each failure to the build stage with its log line.
