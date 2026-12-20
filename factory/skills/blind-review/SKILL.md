---
name: blind-review
description: Let people compare the output of two models or two prompts without the names. Use it before you change the model or the prompt of a product feature.
metadata:
  author: Anubhav Sigdel
---

# Blind review

An automatic score can miss what people feel. This guide asks people which of two outputs is better, and it hides which side is which.

## Make the pairs

1. Use the same input for the two sides: the same case, the same test account, the same date and the same prompt version. Change only the thing that you compare.
2. Save the full conversation of each side, with each earlier turn. Never make a pair from a log that cuts the text.
3. Leave out an output that a person cannot judge, for example internal JSON.
4. Select the left side and the right side with a hash of the pair id. Each side must get each model about half of the time.

## Make the page

- Show the input first, then "Chat 1" and "Chat 2" next to each other.
- Give three answers: "Chat 1 is better", "Tied" and "Chat 2 is better". Add an optional note.
- Save the votes of each reviewer apart from the votes of other reviewers.
- Hide the results until a person asks for them. Never show a model name next to an output.

## Report

1. Give the number of reviewers and the number of pairs.
2. For each group of cases, give the share that preferred each side, without the ties, with the 95% Wilson interval.
3. Use a two-sided sign test against no preference.
4. Show the notes with the side that each reviewer preferred.

Never change the cases, the correct answers or the limits to get a better number.
