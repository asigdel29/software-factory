# Feature handoff template

Copy this text into a parent ticket. Product and design write the first part. Engineering writes the part that product cannot answer. Remove this paragraph from the ticket.

## Surfaces

- Main surface: <the one surface that it matters to most>
- Other surfaces: <each other surface that it changes>

## Design

- Design file:
- Designer:
- Copy: the design file is the source of truth. Do not paste the copy into this ticket.

## What ships

<1 to 3 sentences: what the user sees and does>

## Done when

- [ ] <a result that a person can see or a test can prove>

## Analytics

Event names are the same on each platform, and each event has a `platform` property.

- [ ] Event: <name>. Properties: <names>.

## Impact check

Optional. Examine these numbers 1, 3, 7 and 14 days after the release. Use the event names from Analytics.

- Event that shows that people saw it:
- Event that shows that people used it:
- Number that must change:
- Numbers that must not get worse:

## Links and messages

Build the three links for each feature.

- [ ] Link for push notifications:
- [ ] Link for messages in the app:
- [ ] Web link:

Decide each message: "Build", or "Skip" with a reason.

- [ ] Notification in the app:
- [ ] App store event:
- [ ] Push notification:
- [ ] Guide or message in the app:

## Platform notes

<Each difference between the platforms. If a platform does not ship it, cancel that sub-issue with the reason.>

## Engineering behavior

Answer each one, or write "Not needed" with a reason. Eng fills in anything product can't answer. Copy each answer that needs work into the acceptance criteria of the sub-issue that builds it. There, name the test or check that proves it, or write "judgment".

### What the user feels

- [ ] Perceived latency: what does the user see while it loads (skeleton or placeholder), and what's the target load time?
- [ ] Optimistic UI: which actions show their result before the server confirms? What does the user see if the server then says no?
- [ ] Coyote time: does any action have a deadline or timer? If yes, how long is the grace window after it ends?
- [ ] Hitstop: does a key moment need a short pause (about 0.1 seconds) so it lands? The pause must never block the next tap.
- [ ] Impact frame: which one moment gets the strongest visual or haptic? What replaces it when Reduce Motion is on?
- [ ] Progressive disclosure: what shows first, and what stays behind a tap?
- [ ] Information scent: does each button, link and notification tell the user what opens before they tap it?

### What must always hold

- [ ] Caching: what data is stored on the phone, and when does it refresh?
- [ ] Graceful degradation: what does the user see if the server is slow, offline, or returns an error?
- [ ] Rollout: which flag turns it on, with the same key on iOS and Android? What do people see when it's off?
- [ ] Liveness: does every loading or pending state end in a result or an error? What's the longest wait before it ends?
- [ ] Deadlock freedom: can two steps wait for each other forever? Examples: two modals, two jobs, or a screen and a sync.
- [ ] Linearizability: after a save succeeds, does every later read show it, on every device? If old data is OK, say where and for how long.
- [ ] Vacuously true: which checks pass because there is nothing to check? Example: "all items loaded" is true with 0 items. Say what the user sees with 0 items, and test with at least 1 real item.

## Testing

Each PR puts its results in its test evidence section before it's ready for review.
- [ ] End-to-end test: run the full flow from each entry point to the last screen, with one failure case. iOS and Android PRs attach a screenshot or screen recording. Backend PRs run the flow through the public API.
- [ ] Latency test: time the change against the base branch. Give the difference with a 95% interval, and name the test.
- [ ] Regression test: list the existing flows this change can break, and the test that covers each one. If a flow has no test, add one.

## Proof before merge

Before coding, on the main ticket:

- For each affected surface, name the flow to test and what counts as a pass. Cover the failure or recovery path where it matters: stale cache, offline, a slow response, or a deadline boundary.
- Say what fixtures can prove and what needs a signed-in staging run. Name the rollback if the change can affect production.

Before merge, in each PR:

- Link the result, log, screenshot, or video. Include the exact build or commit SHA, environment, and device if relevant.
- Mark each planned check Passed, Failed, Skipped, or Blocked. For a skip or blocker, record why, what's still unverified, and who accepted it. A check that didn't run isn't a pass.

Example: for a notification that opens a screen, a recording with a fixture shows that the tap opens the right screen. It does not prove delivery. A staging run proves that a real notification reaches the device. Link both if both are in scope.

## Sub-issues

Make one sub-issue for each platform: iOS, Android and backend. Each one has its own acceptance criteria and its own pull request.
