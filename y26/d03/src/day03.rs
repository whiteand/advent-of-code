use std::collections::HashSet;

use advent_utils::glam::IVec2;
use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let grid = advent_utils::parse::ascii_grid(file_content);
    let trees_coordinates = grid
        .entries_copy()
        .flat_map(|x| (x.1 == b'#').then_some(x.0))
        .collect::<HashSet<_>>();

    let mut rects = 0usize;

    for [a, b] in trees_coordinates.iter().array_combinations() {
        if a.y != b.y {
            continue;
        }
        if a.x == b.x {
            continue;
        }
        let tl = IVec2::new(a.x.min(b.x), a.y);
        let tr = IVec2::new(a.x.max(b.x), a.y);
        let br = (tr - tl).rotate(IVec2::new(0, 1)) + tr;
        if !trees_coordinates.contains(&br) {
            continue;
        }
        let bl = IVec2::new(tl.x, br.y);
        if !trees_coordinates.contains(&bl) {
            continue;
        }
        rects += 1;
    }

    rects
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
    #[case::example(EXAMPLE, "5")]
    #[case::actual(ACTUAL, "368")]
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
