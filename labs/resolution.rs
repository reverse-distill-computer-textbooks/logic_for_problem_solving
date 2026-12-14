//! Saturate finite propositional clauses and check via a truth table.
use std::collections::BTreeSet;

type Clause = BTreeSet<i8>;

fn tautology(c: &Clause) -> bool {
    c.iter().any(|&x| c.contains(&-x))
}

fn refutes(clauses: &[Clause]) -> bool {
    let mut known: BTreeSet<_> = clauses.iter()
        .filter(|c| !tautology(c)).cloned().collect();
    while !known.contains(&Clause::new()) {
        let mut added = BTreeSet::new();
        for (i, left) in known.iter().enumerate() {
            for right in known.iter().skip(i + 1) {
                for &pivot in left {
                    if right.contains(&-pivot) {
                        let out: Clause = left.iter().filter(|&&x| x != pivot)
                            .chain(right.iter().filter(|&&x| x != -pivot))
                            .copied().collect();
                        if !tautology(&out) {
                            added.insert(out);
                        }
                    }
                }
            }
        }
        if added.is_subset(&known) {
            return false;
        }
        known.extend(added);
    }
    true
}

fn has_model(clauses: &[Clause]) -> bool {
    (0u8..4).any(|assignment| clauses.iter().all(|c| c.iter().any(|&x| {
        let bit = 1 << (x.unsigned_abs() - 1);
        (assignment & bit != 0) == (x > 0)
    })))
}

fn main() {
    let demo = [Clause::from([1, 2]), Clause::from([-1]), Clause::from([-2])];
    println!("empty clause derived: {}", refutes(&demo));
    println!("model exists: {}", has_model(&demo));
}

#[test]
fn exhaustive_clause_families() {
    let choices: Vec<Clause> = [0, 1, -1].into_iter().flat_map(|a| {
        [0, 2, -2].into_iter().map(move |b| {
            [a, b].into_iter().filter(|&x| x != 0).collect()
        })
    }).collect();
    for subset in 0..(1 << choices.len()) {
        let clauses: Vec<_> = choices.iter().enumerate()
            .filter(|(i, _)| subset & (1 << i) != 0)
            .map(|(_, c)| c.clone()).collect();
        assert_ne!(refutes(&clauses), has_model(&clauses));
    }
    assert!(!refutes(&[Clause::from([1, -1])]));
    assert!(refutes(&[Clause::from([1, 2]), Clause::from([-1]), Clause::from([-2])]));
}
