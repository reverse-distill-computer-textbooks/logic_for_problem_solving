//! Compare least-model construction with exhaustive models for ground Horn rules.
const RULES: [(u8, u8); 5] = [(0, 1), (1, 2), (3, 4), (8, 8), (4, 2)];

fn closure(rules: &[(u8, u8)]) -> u8 {
    let mut known = 0;
    loop {
        let before = known;
        for &(premises, head) in rules {
            if known & premises == premises {
                known |= head;
            }
        }
        if before == known {
            return known;
        }
    }
}

fn model_intersection(rules: &[(u8, u8)], atoms: u32) -> u8 {
    let mut common = (1 << atoms) - 1;
    for assignment in 0..(1 << atoms) {
        if rules.iter().all(|&(p, h)| assignment & p != p || assignment & h != 0) {
            common &= assignment;
        }
    }
    common
}

fn main() {
    println!("least model: {:04b}", closure(&RULES));
    println!("model intersection: {:04b}", model_intersection(&RULES, 4));
}

#[test]
fn exhaustive_program_subsets() {
    for subset in 0..(1 << RULES.len()) {
        let mut rules: Vec<_> = RULES.iter().enumerate()
            .filter(|(i, _)| subset & (1 << i) != 0)
            .map(|(_, r)| *r).collect();
        let known = closure(&rules);
        assert_eq!(known, model_intersection(&rules, 4));
        rules.reverse();
        assert_eq!(closure(&rules), known);
    }
    assert_eq!(closure(&RULES), 7);
}
