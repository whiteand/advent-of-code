use itertools::Itertools;

fn count_distance(instructions: &[u8]) -> usize {
    let pattern = RAINBOW;
    let mut steps = 0;
    let mut p = 0;
    for i in instructions {
        if pattern[p % pattern.len()] == *i {
            steps += pattern.len();
            continue;
        }
        while pattern[p % pattern.len()] != *i {
            steps += 1;
            p += 1;
        }
    }
    steps
}

const RAINBOW: &'static [u8] = b"roygbv";

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    count_distance(&file_content.trim().as_bytes())
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut instruction = file_content.trim().as_bytes().to_owned();
    instruction.sort_by_key(|c| {
        RAINBOW
            .into_iter()
            .cycle()
            .skip(1)
            .find_position(|x| **x == *c)
            .map(|(p, _)| p)
            .unwrap()
    });
    instruction.reverse();
    count_distance(&instruction)
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "16")]
    #[case::example("roygbv", "11")]
    #[case::example("vbgyor", "30")]
    #[case::example("vvvvvv", "35")]
    #[case::actual(ACTUAL, "3397")]
    #[ignore]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example("rybryb", "32")]
    #[case::example("vrvbvg", "33")]
    #[case::actual(ACTUAL, "5515")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
