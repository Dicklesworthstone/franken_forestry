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

fn menu(i: usize, alternatives: Vec<Column>) -> StandMenu {
    StandMenu {
        stand: StandId::new(format!("S{i:03}")).unwrap(),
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

#[test]
fn complete_menus_find_the_best_later_prescription_with_required_actions() {
    let choices = [
        menu(0, vec![column(1, -2, [1, 1])]),
        menu(
            1,
            vec![
                column(2, 14, [8, 0]),
                column(3, 10, [4, 4]),
                column(4, 7, [1, 6]),
            ],
        ),
        menu(
            2,
            vec![
                column(5, 12, [7, 0]),
                column(6, 9, [3, 4]),
                column(7, 8, [2, 5]),
                column(8, 4, [0, 7]),
            ],
        ),
    ];
    let rows = [band(0, 7), band(10, 14)];
    let mut work = WorkBudget::default();
    let problem = Selection::from_menus(&choices, &rows, &mut work).unwrap();
    let result = problem.solve(100, &mut work).unwrap();
    assert_eq!(result.independent.value, WideFrac::integer(24));
    assert_eq!(result.independent.violations, [0, 1]);
    let winner = result.optimum.unwrap();
    assert_eq!(winner.method, Method::ExactSearch);
    assert_eq!(winner.selected, [1, 3, 7].map(|id| Digest32([id; 32])));
    assert_eq!(winner.checked.value, WideFrac::integer(16));
    assert_eq!(
        winner.checked.totals,
        [WideFrac::integer(7), WideFrac::integer(10)]
    );
    assert_eq!(
        problem.check(&winner.selected, &mut work).unwrap(),
        winner.checked
    );
    // Exhausting the cap after finding a feasible plan must still refuse an
    // optimality claim. The complete search succeeds at the exact node cap.
    assert_eq!(
        problem.solve(result.visited - 1, &mut work).unwrap_err(),
        SearchError::Limit
    );
    assert_eq!(
        problem
            .solve(result.visited, &mut work)
            .unwrap()
            .optimum
            .unwrap()
            .selected,
        winner.selected
    );
}

#[test]
fn variable_menus_match_exhaustive_values_rows_and_tie_priority() {
    let mut rng = 9109_u64;
    let mut draw = |n: u64| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        i128::from((rng >> 32) % n)
    };
    let mut counts = [0; 3];
    for trial in 0..96 {
        let n = 1 + trial % 6;
        let data: Vec<Vec<[i128; 3]>> = (0..n)
            .map(|_| {
                let size = 1 + draw(4) as usize;
                (0..size)
                    .map(|_| [draw(31) - 18, draw(10), draw(7)])
                    .collect()
            })
            .collect();
        let mut serial = 0_u8;
        let choices: Vec<_> = data
            .iter()
            .enumerate()
            .map(|(i, offered)| {
                menu(
                    i,
                    offered
                        .iter()
                        .map(|&[value, x, y]| {
                            serial += 1;
                            column(serial, value, [x, y])
                        })
                        .collect(),
                )
            })
            .collect();
        let cap = draw((10 + 4 * n) as u64);
        let floor = draw(10);
        let ceiling = floor + draw(8);
        let rows = [band(0, cap), band(floor, ceiling)];

        // The oracle enumerates original menu indices with ordinary integer
        // sums. It neither calls the row checker nor uses search bounds.
        let mut expected: Option<(i128, Vec<usize>, [i128; 2])> = None;
        let combinations = data.iter().map(Vec::len).product();
        for mut number in 0..combinations {
            let (mut value, mut x, mut y) = (0, 0, 0);
            let mut indices = Vec::new();
            for offered in &data {
                let j = number % offered.len();
                number /= offered.len();
                indices.push(j);
                let [pv, a, b] = offered[j];
                value += pv;
                x += a;
                y += b;
            }
            if x > cap || y < floor || y > ceiling {
                continue;
            }
            let better = expected.as_ref().is_none_or(|(prior, path, _)| {
                if value != *prior {
                    return value > *prior;
                }
                for (i, (&a, &b)) in indices.iter().zip(path).enumerate() {
                    if a != b {
                        return if data[i][a][0] == data[i][b][0] {
                            a < b
                        } else {
                            data[i][a][0] > data[i][b][0]
                        };
                    }
                }
                false
            });
            if better {
                expected = Some((value, indices, [x, y]));
            }
        }
        let mut work = WorkBudget::default();
        let problem = Selection::from_menus(&choices, &rows, &mut work).unwrap();
        let result = problem.solve(6000, &mut work).unwrap();
        match (result.optimum, expected) {
            (Some(solution), Some((value, path, totals))) => {
                assert_eq!(solution.checked.value, WideFrac::integer(value));
                assert_eq!(solution.checked.totals, totals.map(WideFrac::integer));
                let ids: Vec<_> = path
                    .iter()
                    .enumerate()
                    .map(|(i, &j)| choices[i].alternatives[j].id)
                    .collect();
                assert_eq!(solution.selected, ids, "trial {trial}");
                assert_eq!(solution.checked, problem.check(&ids, &mut work).unwrap());
                counts[usize::from(solution.method == Method::ExactSearch)] += 1;
            }
            (None, None) => counts[2] += 1,
            _ => panic!("search and independent oracle disagree on trial {trial}"),
        }
    }
    assert!(counts.into_iter().all(|n| n > 0));
}

#[test]
fn menu_floors_keep_lower_value_options_and_exact_fractional_ties() {
    let mut work = WorkBudget::default();
    let third = WideFrac::integer(1)
        .div(&WideFrac::integer(3), &mut work)
        .unwrap();
    let two_thirds = third.add(&third, &mut work).unwrap();
    let half = WideFrac::integer(1)
        .div(&WideFrac::integer(2), &mut work)
        .unwrap();
    let mut best_alone = column(1, 0, [0, 0]);
    best_alone.value = third.negated();
    best_alone.uses = vec![third.clone(), WideFrac::integer(0)];
    let mut needed = column(2, 0, [0, 0]);
    needed.value = half.negated();
    needed.uses = vec![two_thirds.clone(), third.clone()];
    let mut tied = needed.clone();
    tied.id = Digest32([3; 32]);
    let choices = [menu(
        0,
        vec![best_alone, needed, tied, column(4, -1, [1, 0])],
    )];
    let rows = [
        Band {
            minimum: two_thirds.clone(),
            maximum: two_thirds.clone(),
        },
        Band {
            minimum: third.clone(),
            maximum: third.clone(),
        },
    ];
    let problem = Selection::from_menus(&choices, &rows, &mut work).unwrap();
    let winner = problem.solve(20, &mut work).unwrap().optimum.unwrap();
    assert_eq!(winner.method, Method::ExactSearch);
    assert_eq!(winner.selected, [Digest32([2; 32])]);
    assert_eq!(winner.checked.value, half.negated());
    assert_eq!(winner.checked.totals, [two_thirds, third]);
    assert!(winner.checked.violations.is_empty());
}

#[test]
fn menu_validation_and_plan_replay_refuse_missing_or_foreign_choices() {
    let mut work = WorkBudget::default();
    let rows = [band(0, 5), band(0, 5)];
    let original = [
        menu(0, vec![column(1, 1, [1, 1])]),
        menu(1, vec![column(2, 2, [0, 1]), column(3, 3, [1, 0])]),
    ];
    for choices in [
        Vec::new(),
        vec![menu(0, Vec::new())],
        vec![original[1].clone(), original[0].clone()],
        vec![original[0].clone(), original[0].clone()],
        vec![original[0].clone(), menu(1, vec![column(1, 2, [1, 0])])],
        vec![menu(0, vec![column(1, 0, [-1, 0])])],
        vec![menu(
            0,
            vec![Column {
                id: Digest32([1; 32]),
                value: WideFrac::integer(0),
                uses: vec![WideFrac::integer(0)],
            }],
        )],
    ] {
        assert!(Selection::from_menus(&choices, &rows, &mut work).is_err());
    }
    let problem = Selection::from_menus(&original, &rows, &mut work).unwrap();
    for path in [
        vec![],
        vec![1],
        vec![1, 3, 2],
        vec![2, 1],
        vec![1, 1],
        vec![1, 9],
    ] {
        let selected: Vec<_> = path.into_iter().map(|id| Digest32([id; 32])).collect();
        assert!(problem.check(&selected, &mut work).is_err());
    }
}

#[test]
fn menu_work_and_recursion_limits_never_masquerade_as_infeasibility() {
    let choices: Vec<_> = (0..129)
        .map(|i| menu(i, vec![column(i as u8, 0, [1, 0])]))
        .collect();
    let mut work = WorkBudget::default();
    let feasible = [band(0, 129), band(0, 0)];
    let result = Selection::from_menus(&choices, &feasible, &mut work)
        .unwrap()
        .solve(0, &mut work)
        .unwrap();
    assert_eq!(result.visited, 0);
    assert_eq!(result.optimum.unwrap().method, Method::Independent);
    let infeasible = [band(0, 128), band(0, 0)];
    let problem = Selection::from_menus(&choices, &infeasible, &mut work).unwrap();
    assert_eq!(
        problem.solve(10_000, &mut work).unwrap_err(),
        SearchError::Limit
    );
    assert!(matches!(
        problem.solve(10_000, &mut WorkBudget::new(0).unwrap()),
        Err(SearchError::Arithmetic(_))
    ));
}

#[test]
fn paired_entry_point_and_general_menus_return_the_same_decision() {
    let pairs = [
        stand(0, [column(1, 9, [6, 1]), column(2, 9, [1, 6])]),
        stand(1, [column(3, 9, [6, 1]), column(4, 9, [1, 6])]),
        stand(2, [column(5, 4, [3, 2]), column(6, -3, [0, 0])]),
    ];
    let menus: Vec<_> = pairs
        .iter()
        .map(|pair| StandMenu {
            stand: pair.stand.clone(),
            alternatives: pair.alternatives.to_vec(),
        })
        .collect();
    for capacity in [0, 2, 7, 8, 10, 15] {
        let rows = [band(0, capacity), band(0, capacity)];
        let mut work = WorkBudget::default();
        let pair = Selection::new(&pairs, &rows, &mut work)
            .unwrap()
            .solve(100, &mut work)
            .unwrap();
        let general = Selection::from_menus(&menus, &rows, &mut work)
            .unwrap()
            .solve(100, &mut work)
            .unwrap();
        assert_eq!(pair.independent, general.independent);
        assert_eq!(pair.visited, general.visited);
        assert_eq!(
            pair.optimum
                .map(|plan| (plan.method, plan.selected, plan.checked)),
            general
                .optimum
                .map(|plan| (plan.method, plan.selected, plan.checked))
        );
    }
}
