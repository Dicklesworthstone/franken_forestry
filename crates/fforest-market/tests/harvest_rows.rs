use fforest_core::{
    ids::{Digest32, StandId},
    money::wide::{WideFrac, WorkBudget},
};
use fforest_market::regime::rows::*;

fn column(n: u8, value: i128, uses: [i128; 2]) -> Column {
    Column {
        id: Digest32([n; 32]),
        value: WideFrac::integer(value),
        uses: uses.into_iter().map(WideFrac::integer).collect(),
    }
}
fn band(min: i128, max: i128) -> Band {
    Band {
        minimum: WideFrac::integer(min),
        maximum: WideFrac::integer(max),
    }
}
fn stand(i: u8, alternatives: [Column; 2]) -> StandChoice {
    StandChoice {
        stand: StandId::new(format!("S{i}")).unwrap(),
        alternatives,
    }
}

#[test]
fn row_replay_rejects_incomplete_and_foreign_plans_and_checks_both_sides() {
    let mut work = WorkBudget::default();
    let rows = [band(0, 7), band(2, 9)];
    let mut stands = [
        stand(1, [column(1, 8, [6, 0]), column(2, 0, [0, 3])]),
        stand(2, [column(3, 5, [4, 1]), column(4, -1, [1, 2])]),
    ];
    let problem = Selection::new(&stands, &rows, &mut work).unwrap();
    let ids = |a, b| [Digest32([a; 32]), Digest32([b; 32])];
    for path in [
        &ids(1, 1)[..],
        &ids(1, 3)[..1],
        &ids(3, 1)[..],
        &ids(2, 9)[..],
    ] {
        assert!(problem.check(path, &mut work).is_err());
    }
    let best = problem.solve(20, &mut work).unwrap();
    assert_eq!(best.independent.violations, [0, 1]);
    let plan = best.optimum.unwrap();
    assert_eq!(plan.method, Method::ExactSearch);
    assert_eq!(plan.selected, ids(1, 4));
    assert_eq!(plan.checked.value, WideFrac::integer(7));
    assert_eq!(
        plan.checked.totals,
        [WideFrac::integer(7), WideFrac::integer(2)]
    );
    assert_eq!(
        plan.checked,
        problem.check(&plan.selected, &mut work).unwrap()
    );
    assert_eq!(
        problem.solve(best.visited - 1, &mut work).unwrap_err(),
        SearchError::Limit
    );
    assert!(
        problem
            .solve(best.visited, &mut work)
            .unwrap()
            .optimum
            .is_some()
    );
    let impossible = [band(0, 0), band(0, 0)];
    assert!(
        Selection::new(&stands, &impossible, &mut work)
            .unwrap()
            .solve(100, &mut work)
            .unwrap()
            .optimum
            .is_none()
    );
    stands.swap(0, 1);
    assert!(Selection::new(&stands, &rows, &mut work).is_err());
    stands.swap(0, 1);
    stands[1].alternatives[0].id = stands[0].alternatives[0].id;
    assert!(Selection::new(&stands, &rows, &mut work).is_err());
    stands[1].alternatives[0] = column(3, 1, [-1, 2]);
    assert!(Selection::new(&stands, &rows, &mut work).is_err());
}

#[test]
fn row_search_agrees_with_independent_exhaustive_integer_oracle() {
    let mut rng = 37_u64;
    let mut draw = |n: u64| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        i128::from((rng >> 32) % n)
    };
    let mut counts = [0; 3];
    for trial in 0..96 {
        let mut work = WorkBudget::default();
        let n = 1 + trial % 7;
        // Distinct time rows, signed objectives, ties and mandatory floors.
        let data: Vec<[[i128; 3]; 2]> = (0..n)
            .map(|_| std::array::from_fn(|_| [draw(21) - 12, draw(6), draw(5)]))
            .collect();
        let choices: Vec<_> = data
            .iter()
            .enumerate()
            .map(|(i, arms)| {
                stand(
                    i as u8,
                    std::array::from_fn(|j| {
                        let [v, x, y] = arms[j];
                        column((2 * i + j) as u8, v, [x, y])
                    }),
                )
            })
            .collect();
        let cap = draw(30);
        let floor = draw(14);
        let bands = [band(0, cap), band(floor, floor + 9)];
        let problem = Selection::new(&choices, &bands, &mut work).unwrap();
        let mut expected = None;
        for mask in 0..(1usize << n) {
            let (mut pv, mut x, mut y) = (0, 0, 0);
            for (i, pair) in data.iter().enumerate() {
                let [v, a, b] = pair[(mask >> i) & 1];
                pv += v;
                x += a;
                y += b;
            }
            if x <= cap && (floor..=floor + 9).contains(&y) {
                expected = Some(expected.map_or(pv, |prior: i128| prior.max(pv)));
            }
        }
        let result = problem.solve(256, &mut work).unwrap();
        assert_eq!(
            result.optimum.as_ref().map(|s| s.checked.value.clone()),
            expected.map(WideFrac::integer)
        );
        if let Some(solution) = result.optimum {
            assert!(
                problem
                    .check(&solution.selected, &mut work)
                    .unwrap()
                    .violations
                    .is_empty()
            );
            counts[usize::from(solution.method == Method::ExactSearch)] += 1;
        } else {
            counts[2] += 1;
        }
    }
    assert!(counts.into_iter().all(|x| x > 0));
}

#[test]
fn exact_ties_and_signed_fractional_objectives_are_preserved() {
    let mut work = WorkBudget::default();
    let mut first = column(1, -1, [3, 2]);
    first.value = first.value.div(&WideFrac::integer(3), &mut work).unwrap();
    let mut second = column(2, 0, [3, 2]);
    second.value = first.value.clone();
    let choices = [stand(0, [first, second])];
    let rows = [band(3, 3), band(2, 2)];
    let best = Selection::new(&choices, &rows, &mut work)
        .unwrap()
        .solve(0, &mut work)
        .unwrap()
        .optimum
        .unwrap();
    assert_eq!(best.method, Method::Independent);
    assert_eq!(best.selected, [Digest32([1; 32])]);
    assert_eq!(best.checked.value, choices[0].alternatives[0].value);
    assert!(Selection::new(&choices, &[band(0, 1), band(4, 3)], &mut work).is_err());
}
