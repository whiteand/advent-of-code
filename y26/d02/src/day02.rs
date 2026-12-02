use itertools::Itertools;

const RAINBOW_PATTERN_LEN: usize = 6;

fn get_color_index(b: u8) -> usize {
    b"roygbv"
        .into_iter()
        .find_position(|x| **x == b)
        .map(|(p, _)| p)
        .unwrap()
}

fn get_steps(instructions_with_repeats: impl Iterator<Item = (usize, usize)>) -> usize {
    let mut steps: usize = 0;
    let mut current_position: usize = 0;

    for (instructed_position, repeats) in instructions_with_repeats {
        // Making first transition from `last_pos` to `next_pos`
        steps += if current_position == instructed_position {
            RAINBOW_PATTERN_LEN
        } else {
            (RAINBOW_PATTERN_LEN + instructed_position - current_position) % RAINBOW_PATTERN_LEN
        };

        // Making rest transitions from `next_pos` to next `next_pos`
        steps += (repeats - 1) * RAINBOW_PATTERN_LEN;

        current_position = instructed_position;
    }

    steps
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let instructions_with_repeats = file_content
        .trim()
        .as_bytes()
        .into_iter()
        .copied()
        .map(|b| (get_color_index(b), 1));

    get_steps(instructions_with_repeats)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut instruction_count = [0usize; RAINBOW_PATTERN_LEN];
    for i in file_content.trim().as_bytes() {
        instruction_count[get_color_index(*i)] += 1;
    }

    let instructions_with_repeats = std::iter::once(0)
        .chain((1..RAINBOW_PATTERN_LEN).rev())
        .flat_map(|pos| {
            let n = instruction_count[pos];
            if n == 0 { None } else { Some((pos, n)) }
        });

    get_steps(instructions_with_repeats)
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
