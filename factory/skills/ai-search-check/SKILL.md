---
name: ai-search-check
description: Check what AI assistants say about a product, and find the pages to repair. Use it when someone asks if ChatGPT or another assistant recommends the product, or why it recommends a competitor.
metadata:
  author: Anubhav Sigdel
---

# AI search check

People ask an assistant before they choose a product. This guide measures what the assistants answer, compares it with the facts and finds the cause on your pages.

## Write the questions

1. Write 20 questions that a buyer asks before they know your name. Use the words of real support messages and search reports.
2. Write 5 questions that contain your name.
3. Save the list. Do not change it after the first run, or you cannot compare two runs.

## Collect the answers

1. Ask each question in a new chat with no account history, in each assistant that your buyers use.
2. Ask each question three times. The answers change between runs.
3. Save the full answer, each link, the date and the name of the assistant.

## Score each answer

Give each answer one value in each column.

| Column | Values |
|---|---|
| Present | Your product is in the answer, or it is not |
| Position | Recommended first, one of many, or only named |
| Source | The answer links to your page, to another page, or to no page |
| Correct | Each fact is correct, or the list of the incorrect facts |

Give each rate with its 95% Wilson interval. A small sample has a wide interval, so do not report a small change as a gain.

## Find the cause

1. For each incorrect fact, search for the page that contains it. Repair your page first. Then ask the owner of the other page to repair it.
2. For each answer that recommends a competitor, read its links. Write the fact that those pages give and your pages do not give.
3. Examine your own pages. The text must be in the HTML, the robots file must permit the crawlers that you want, and one page must answer one question.

## Report

List the repairs, and sort them by the number of questions that each one can change. For each repair, give the page, the present text and the new text. Publish only facts that you can prove. Do not write false reviews or hidden text.

Repeat the same questions after the assistants read the new pages, and give the difference with its interval.
