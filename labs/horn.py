"""Compare least-model construction with exhaustive models for ground Horn rules."""
import sys

# Each rule (premises, head) uses a bit set of premises and a one-bit head.
RULES = ((0, 1), (1, 2), (3, 4), (8, 8), (4, 2))


def closure(rules):
    """Repeat whole passes until none of the rules can add an atom."""
    known = 0
    while True:
        before = known
        for premises, head in rules:
            if known & premises == premises:
                known |= head
        if before == known:
            return known


def model_intersection(rules, atoms):
    """Independent semantic oracle: intersect all satisfying assignments."""
    common = (1 << atoms) - 1
    for assignment in range(1 << atoms):
        if all(assignment & premises != premises or assignment & head
               for premises, head in rules):
            common &= assignment
    return common


def test():
    for subset in range(1 << len(RULES)):
        rules = [r for i, r in enumerate(RULES) if subset & (1 << i)]
        assert closure(rules) == model_intersection(rules, 4)
        assert closure(rules[::-1]) == closure(rules)
    assert closure(RULES) == 7


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        print(f"least model: {closure(RULES):04b}")
        print(f"model intersection: {model_intersection(RULES, 4):04b}")
