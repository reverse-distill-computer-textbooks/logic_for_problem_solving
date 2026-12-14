# Cross-chapter review

## Same program, different costs

**Question.** A catalog has 80,000 facts split across 200 independent rooms. One request asks whether room B needs a humidity check. Another asks for the full list of rooms needing checks every minute. Should both requests use the same control policy?

**Answer.** For one bound room, a query-directed engine can use indexes to avoid unrelated facts. For repeated global requests over a mostly static catalog, materialization may pay off; measure maintenance cost when facts change. Neither recommendation establishes that the rules are semantically correct.

## Frame facts are not default facts everywhere

**Question.** A planner moves a crate but does not change its label. How is that different from a later observation that the label is unknown?

**Answer.** The action model makes an inertia commitment for facts it does not change. Missing evidence is about the information available; it does not entail that the label changed or that it persisted in reality. State whether labels are reified fluents and how observations enter the model.

## Attempts, proofs, and models

**Question.** An implementation times out on a goal, a second one derives the empty clause from the asserted premises and the negated goal, and a third returns an assignment satisfying those same clauses. Can all three results be sound?

**Answer.** A timeout is compatible with either truth value. A sound refutation and an actual satisfying assignment for exactly the same clauses cannot coexist. Check negation polarity, formula conversion, variable scope, and the precise version of the premises before blaming control.

## Edition boundary

This supplemental review is not an appendix from the original edition. For its bibliography and index, see the [1979 author-hosted copy](https://www.doc.ic.ac.uk/~rak/papers/LogicForProblemSolving.pdf), printed pp. 247 and 261.
