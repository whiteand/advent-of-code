use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    file_content
        .lines()
        .filter(|x| !x.is_empty())
        .map(|x| u64::from_str_radix(x, 10).unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .fold(1usize, |v, x| v * (x.0 as usize))
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    file_content
        .lines()
        .filter(|x| !x.is_empty())
        .map(|x| u64::from_str_radix(x, 10).unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .fold(1usize, |v, x| v * (x.0 as usize))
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
