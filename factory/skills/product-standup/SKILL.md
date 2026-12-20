---
name: product-standup
description: Write a short update on what changed for users and the team, in product words. Use it for a standup or a weekly summary.
metadata:
  author: Anubhav Sigdel
---

# Product standup

The reader is a product manager or a founder, not a reviewer. Write what changed for the product.

## Rules

- Write what a user sees now, or what the team can now measure.
- Do not write pull request numbers, branch names, file paths, test counts or tool names.
- Use a number and a before and after, for example "was full name, now first name".
- "Shipped" means that users have it, or that only the deploy remains.
- Put one feature on one line. Put the change that most users see first.
- Write 8 to 15 lines. Remove a section that has no lines.

## Format

```markdown
Shipped
- <feature>. <why it matters, or before and after>.

Checked
- <how we know that it works>

Needs to go live
- <the step that remains, and its owner>

Open questions
- <the decision that a person must make>
```
