use itertools::Itertools;

const RAINBOW_PATTERN_LEN: usize = 6;

fn get_steps_after_move(old_pos: usize, new_pos: usize) -> usize {
    if old_pos == new_pos {
        RAINBOW_PATTERN_LEN
    } else {
        (RAINBOW_PATTERN_LEN + new_pos - old_pos) % RAINBOW_PATTERN_LEN
    }
}

fn get_color_index(b: u8) -> usize {
    b"roygbv"
        .into_iter()
        .find_position(|x| **x == b)
        .map(|(p, _)| p)
        .unwrap()
}

fn get_steps(instructed_positions: impl Iterator<Item = (usize, usize)>) -> usize {
    const INITIAL_POSITION: usize = 0;

    std::iter::once((INITIAL_POSITION, 0))
        .chain(instructed_positions)
        .tuple_windows()
        .map(|((old_pos, _), (new_pos, n))| {
            get_steps_after_move(old_pos, new_pos) + (n - 1) * RAINBOW_PATTERN_LEN
        })
        .sum()
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    get_steps(
        file_content
            .trim()
            .as_bytes()
            .into_iter()
            .copied()
            .map(|b| get_color_index(b))
            .map(|p| (p, 1)),
    )
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut instruction_count = [0usize; RAINBOW_PATTERN_LEN];
    for i in file_content.trim().as_bytes() {
        instruction_count[get_color_index(*i)] += 1;
    }

    let transitions_to_different_colors = std::iter::once(0)
        .chain((1..RAINBOW_PATTERN_LEN).rev())
        .flat_map(|pos| {
            let n = instruction_count[pos];
            if n == 0 { None } else { Some((pos, n)) }
        });

    get_steps(transitions_to_different_colors)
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
