use std::collections::{BTreeMap, HashMap};

use advent_utils::glam::IVec3;
use itertools::Itertools;

use crate::model::{Orientation, ScannerPositions};

use super::parse::parse_scanners;

#[tracing::instrument(skip(file_content))]
pub fn part1(mut file_content: &str) -> usize {
    let scanners = parse_scanners(&mut file_content).unwrap();
    let distances = scanners
        .iter()
        .map(|scanner| scanner.distances())
        .collect_vec();

    const MIN_SIMILARITY: usize = 12;
    let connections = distances
        .iter()
        .array_combinations::<2>()
        .map(|[d1, d2]| d1.get_same_distances(d2))
        .filter(|matching_distances| {
            matching_distances.matches[0].len() >= MIN_SIMILARITY * (MIN_SIMILARITY - 1) / 2
        })
        .collect_vec();

    let mut aliases = connections.iter().map(|c| c.get_aliases()).collect_vec();

    let mut scanner_positions = ScannerPositions::new();

    scanner_positions.set_position(scanners[0].id, Orientation::identity());

    for a in &aliases {
        println!("{:?} -> {:?}", a.scanner_ids[0], a.scanner_ids[1]);
    }

    while let Some((alias_ind, real_ind)) = aliases
        .iter()
        .enumerate()
        .flat_map(|(i, a)| {
            let has_position = a
                .scanner_ids
                .map(|s| scanner_positions.get_position(s).is_some());
            if has_position[0] == has_position[1] {
                return None;
            }
            Some((i, if has_position[0] { 0usize } else { 1 }))
        })
        .next()
    {
        let measurements = aliases[alias_ind].scanner_ids.map(|id| {
            scanners
                .iter()
                .find(|s| s.id == id)
                .unwrap()
                .measurements
                .as_slice()
        });

        scanner_positions.infer(&aliases[alias_ind], measurements, real_ind);

        aliases.swap_remove(alias_ind);
    }

    println!("{:?}", scanner_positions);

    file_content.len()
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    file_content.len()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "0")]
    // #[case::actual(ACTUAL, "0")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "0")]
    // #[case::actual(ACTUAL, "0")]
    #[ignore]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
