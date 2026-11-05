use std::collections::VecDeque;

use advent_utils::math::get_basis::get_basis_vec3;
use itertools::Itertools;

use crate::model::{Orientation, State};

use super::parse::parse_state;

const MIN_SIMILARITY: usize = 12;

fn process(mut file_content: &str) -> State {
    let mut state = parse_state(&mut file_content).unwrap();

    let mut scanner_ids = VecDeque::new();

    let zero_scanner_id = state.scanner_ids().find(|x| x.0 == 0).unwrap();

    let zero_scanner_orientation = Orientation::identity();

    state.set_orientation(zero_scanner_id, zero_scanner_orientation);

    state.add_real_points(
        state
            .get_views(zero_scanner_id)
            .iter()
            .map(|p| zero_scanner_orientation.view_to_real(*p))
            .collect_vec(),
    );

    scanner_ids.extend(state.scanner_ids().filter(|x| x.0 != 0));

    while let Some(scanner_id) = scanner_ids.pop_front() {
        let views = state.get_views(scanner_id);
        let mut orientation = None;

        'basis: for basis in get_basis_vec3(&views) {
            let indexes = basis.indexes;
            let view_basis = indexes.map(|i| views[i]);
            for real_basis in state.get_reals_for_views(view_basis) {
                let real_basis_arr = *real_basis.as_array().unwrap();
                let Some(probable_orientation) = Orientation::infer(real_basis_arr, view_basis)
                else {
                    continue;
                };
                let cnt = views
                    .iter()
                    .filter(|v| {
                        state
                            .real_points()
                            .contains(&probable_orientation.view_to_real(**v))
                    })
                    .count();
                if cnt >= MIN_SIMILARITY {
                    _ = orientation.insert(probable_orientation);
                    break 'basis;
                }
            }
        }

        if let Some(orientation) = orientation {
            state.add_real_points(
                views
                    .into_iter()
                    .map(|v| orientation.view_to_real(*v))
                    .collect::<Vec<_>>(),
            );
            state.set_orientation(scanner_id, orientation);
        } else {
            scanner_ids.push_back(scanner_id);
        }
    }
    state
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    process(file_content).real_points().len()
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let state = process(file_content);

    state
        .scanner_ids()
        .array_combinations::<2>()
        .map(|[ai, bi]| {
            let ao = state.get_orientation(ai).unwrap();
            let bo = state.get_orientation(bi).unwrap();
            ao.origin.manhattan_distance(bo.origin) as usize
        })
        .max()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "79")]
    // #[case::actual(ACTUAL, "350")] // too long
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "3621")]
    // #[case::actual(ACTUAL, "10895")] // too long
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
