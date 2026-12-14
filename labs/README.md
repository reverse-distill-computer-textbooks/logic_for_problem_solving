# Logic and control labs

These original, standard-library programs contrast proof procedures with independent semantic oracles. Run from the repository root:

```sh
for lab in horn resolution; do
  python3 "labs/$lab.py" --test
  rustc --edition=2021 -D warnings --test "labs/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
  rustc --edition=2021 -D warnings "labs/$lab.rs" -o "/tmp/$lab"
  python3 "labs/$lab.py" > "/tmp/$lab-python.txt"
  "/tmp/$lab" > "/tmp/$lab-rust.txt"
  diff -u "/tmp/$lab-python.txt" "/tmp/$lab-rust.txt"
done
```

## Ground Horn rules

[Python](horn.py) · [Rust](horn.rs)

Each bit names an atom. Premise mask zero contributes a fact; the head consists of exactly one bit. The demo seeds the first atom, derives the next two, and leaves the fourth unset because its self-loop cannot provide evidence. Across 32 rule subsets, the tests compare forward chaining against the intersection of all models over four atoms, and check reversed scan order. Changing order can change the number of passes, not the least fixed point. This example has no variables, function symbols, negative premises, or integrity constraints.

## Propositional resolution

[Python](resolution.py) · [Rust](resolution.rs)

The demo refutes the disjunction of two atoms together with their separate negations. Each resolvent removes one complementary pair, not every such pair. Tautologies can be discarded and the empty clause means contradiction. Tests compare saturation to an independent truth table across all 512 families of the nine non-tautological clauses on two atoms, including the empty clause, and add a tautology check. Truth tables here are restricted to two atoms. The finite saturation algorithm is deliberately simple: no indexing, subsumption, first-order unification, or industrial SAT heuristics.
