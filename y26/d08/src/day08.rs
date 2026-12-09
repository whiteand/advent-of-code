#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    solve(file_content, 0)
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    solve(file_content, 100000000000000)
}
#[tracing::instrument]
pub fn solve(file_content: &str, start_offset: usize) -> String {
    let (seed, start, length) = parse(file_content).unwrap();
    let start = start + start_offset;
    let seed = seed.as_bytes();

    String::from_utf8_lossy(
        &((start - 1)..(start - 1 + length))
            .map(|i| seed[get_source_index(seed.len(), i)])
            .collect::<Vec<_>>(),
    )
    .to_string()
}

fn get_source_index(len: usize, mut i: usize) -> usize {
    println!("len={len}, i={i}");
    loop {
        println!("i={i}");
        if i < len {
            return i;
        }
        let offset = i - len;
        let n = ((offset * 8 + 1).isqrt() - 1) / 2;

        i = (n * (n + 5)) / 2 - offset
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
    #[case::actual(ACTUAL, "trcksvgfttvcksvg")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
