"""Saturate finite propositional clauses and check via a truth table."""
from itertools import combinations, product
import sys


def refutes(clauses):
    known = {frozenset(c) for c in clauses if not any(-x in c for x in c)}
    while frozenset() not in known:
        added = set()
        for left, right in combinations(known, 2):
            for pivot in left:
                if -pivot in right:
                    out = (left - {pivot}) | (right - {-pivot})
                    if not any(-x in out for x in out):
                        added.add(out)
        if added <= known:
            return False
        known |= added
    return True


def has_model(clauses):
    return any(all(any(bits[abs(x) - 1] == (x > 0) for x in c)
                   for c in clauses)
               for bits in product((False, True), repeat=2))


def test():
    choices = [tuple(x for x in (a, b) if x)
               for a, b in product((0, 1, -1), (0, 2, -2))]
    for subset in range(1 << len(choices)):
        clauses = [c for i, c in enumerate(choices) if subset & (1 << i)]
        assert refutes(clauses) != has_model(clauses)
    assert not refutes([(1, -1)])
    assert refutes([(1, 2), (-1,), (-2,)])


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        demo = [(1, 2), (-1,), (-2,)]
        print(f"empty clause derived: {str(refutes(demo)).lower()}")
        print(f"model exists: {str(has_model(demo)).lower()}")
