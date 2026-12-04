use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    file_content
        .trim()
        .lines()
        .map(|barcode| get_min_program_length(&barcode.as_bytes()))
        .sum()
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut combined = Vec::with_capacity(file_content.len());
    for line in file_content.trim().lines() {
        combined.extend_from_slice(line.as_bytes());
    }

    get_min_program_length(&combined)
}

fn get_min_program_length(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&len| {
            (0..len).all(|pos| {
                barcode[pos..]
                    .iter()
                    .step_by(len)
                    .copied()
                    .filter(|x| *x != b'?')
                    .dedup()
                    .take(2)
                    .count()
                    <= 1
            })
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "31")]
    #[case::actual(ACTUAL, "7934")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "16")]
    #[case::actual(ACTUAL, "1684")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
