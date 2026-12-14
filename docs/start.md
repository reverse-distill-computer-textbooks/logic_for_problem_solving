# Start here

The same clauses can support two useful procedures. A forward engine starts with facts and asks what follows. A backward engine starts with a query and asks what would suffice. This is the book’s main design distinction: **what follows** versus **which work you do to find it**.

## Read against the 1979 edition

Use the [author-hosted original](https://www.doc.ic.ac.uk/~rak/papers/LogicForProblemSolving.pdf) and the [matching chapter index](../CHAPTERS.md). A page marked `p. 75` is the printed page, not the PDF viewer number. Topic headings are study prompts, not copied quotations. The longer 2014 commentary is not part of this edition track.

![One rule set feeding two proof paths](../diagrams/logic-control.svg)

## Horn proof lab

Compare bottom-up saturation with the intersection of all models on finite, ground, definite clauses: [Python](../labs/horn.py) · [Rust](../labs/horn.rs).

The finite bound is what turns forward closure into an effective stopping rule. If a read about recursive terms suggests a program that keeps constructing new terms, don't assume the lab's termination result carries over.

## Resolution lab

Compare propositional resolution refutation against model enumeration: [Python](../labs/resolution.py) · [Rust](../labs/resolution.rs).

Resolution search asks for a contradiction. A truth-table oracle independently asks whether any complete assignment satisfies the original clauses. This is a finite cross-check, not a decision procedure for all first-order formulas.

## Choose a reading route

- **Inference first:** [Chapter 3](03.md) for two proof directions, [Chapter 4](04.md) for search, then [Chapter 5](05.md) for control policy.
- **Proof engines:** [Chapter 7](07.md) for the rule, [Chapter 8](08.md) for bookkeeping, then [Chapter 9](09.md) for whole-goal transformations.
- **Meaning under change:** [Chapter 10](10.md) for formulas and clauses, [Chapter 11](11.md) for definitions and failure, and [Chapter 13](13.md) for revision.

The [lab instructions](../labs/README.md) show how to run both implementations. Finish with the [cross-chapter review](review.md).
