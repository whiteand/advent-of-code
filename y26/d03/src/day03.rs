use std::collections::HashSet;

use advent_utils::glam::IVec2;
use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    count_squares(file_content, false)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    count_squares(file_content, true)
}

pub fn count_squares<'a>(input: &str, allow_rotated: bool) -> usize {
    let trees = advent_utils::parse::ascii_grid(input)
        .entries_copy()
        .flat_map(|x| (x.1 == b'#').then_some(x.0))
        .collect::<HashSet<_>>();

    trees
        .iter()
        .array_combinations()
        .flat_map(|[&p1, &p2]| {
            [[p1, p2], [p2, p1]]
                .into_iter()
                .filter(move |[a, b]| a.x < b.x && a.y >= b.y && (allow_rotated || a.y == b.y))
                .flat_map(|[a, b]| {
                    let c = (b - a).rotate(IVec2::Y) + b;
                    trees.contains(&c).then(|| [a, b, c])
                })
                .flat_map(|[a, b, c]| {
                    let d = (c - b).rotate(IVec2::Y) + c;
                    trees.contains(&d).then(|| [a, b, c, d])
                })
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "91")]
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
    #[case::example(EXAMPLE, "196")]
    #[case::actual(ACTUAL, "2072")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
