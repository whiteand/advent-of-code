// Seed: gsvckrtf
// Password start: 1476
// Password length: 16

use advent_utils::nom::AsBytes;
use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let (seed, start, length) = parse(file_content).unwrap();
    solve(seed, start, length)
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let (seed, start, length) = parse(file_content).unwrap();
    solve(seed, start + 100000000000000, length)
}
#[tracing::instrument]
pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let seed = seed.as_bytes();

    String::from_utf8_lossy(
        &((start - 1)..(start - 1 + length))
            .map(|i| get_source_index(seed.as_bytes(), i))
            .collect::<Vec<_>>(),
    )
    .to_string()
}

fn get_source_index(seed: &[u8], mut i: usize) -> u8 {
    loop {
        if i < seed.len() {
            return seed[i];
        }
        let offset = i - seed.len();

        for n in 0.. {
            let expansion_start = n * (n + 1) / 2;
            let expansion_end = (n + 1) * (n + 2) / 2;
            if (expansion_start..expansion_end).contains(&offset) {
                i = n * 2 + expansion_start - offset;
                break;
            }
        }
    }
}

fn parse(mut input: &str) -> advent_utils::winnow::Result<(&str, usize, usize)> {
    use advent_utils::winnow::{self, prelude::*};

    let parse_seed = winnow::combinator::preceded("Seed: ", winnow::ascii::alphanumeric0);
    let parse_start = winnow::combinator::preceded("Password start: ", winnow::ascii::dec_uint);
    let parse_length = winnow::combinator::preceded("Password length: ", winnow::ascii::dec_uint);
    let (seed, _, start, _, length) = (
        parse_seed,
        winnow::ascii::newline,
        parse_start,
        winnow::ascii::newline,
        parse_length,
    )
        .parse_next(&mut input)?;

    Ok((seed, start, length))
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "dceacbed")]
    #[case::actual(ACTUAL, "vtrkcgftvskcvtrk")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "edebcaac")]
    #[case::actual(ACTUAL, "edebcaac")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
