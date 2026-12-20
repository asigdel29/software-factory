---
name: ticket-writing
description: Write a ticket that one pull request can finish and a check can prove. Use it when you file a ticket, rewrite a ticket or divide work into tickets.
metadata:
  author: Anubhav Sigdel
---

# Ticket writing

One ticket gets one pull request. Do not make a ticket that no change needs.

## Where a ticket goes

- A new feature gets one parent ticket. Write it from `templates/feature-handoff.md`.
- The engineering work goes in sub-issues of the parent: one for each platform.
- A bug on one platform is one ticket with no parent.

## Format

Use this format for each ticket that is not a parent.

```markdown
## Description

What the change does and why, in 1 to 3 short paragraphs.

## Acceptance criteria

- [ ] A criterion that a test or a check can prove.

## Scope in

- The work that this ticket includes.

## Scope out

- The work that this ticket does not include.

## Reference

- Links to the design, the code and the related tickets.
```

## Rules

- Search for a ticket that already covers the work before you write a new one.
- Put the ticket id of the platform sub-issue in the title of the pull request, not the parent id.
- Keep each pull request to about 20 files and 200 changed lines. Divide larger work.
- Do not open a second ticket for the same result. Change the acceptance criteria of the first ticket.
- Name the test or the check that proves each criterion, or write "judgment".
