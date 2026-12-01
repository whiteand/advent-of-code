use itertools::Itertools;

pub fn solve<const TOP: usize>(
    file_content: &str,
    cmp: impl Fn(usize, usize) -> core::cmp::Ordering,
) -> usize {
    advent_utils::parse::nums::<usize>(file_content)
        .counts()
        .into_iter()
        .sorted_by(|a, b| cmp(a.1, b.1))
        .take(TOP)
        .map(|x| x.0)
        .product()
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    solve::<3>(file_content, |a, b| b.cmp(&a))
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    solve::<3>(file_content, |a, b| a.cmp(&b))
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "186276")]
    #[case::actual(ACTUAL, "65837772")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "193050")]
    #[case::actual(ACTUAL, "49776384")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
