use itertools::Itertools;

struct State {
    position: usize,
    steps: usize,
}

const RAINBOW_PATTERN_LEN: usize = 6;
impl State {
    fn new() -> Self {
        Self {
            position: 0,
            steps: 0,
        }
    }

    fn move_to(&mut self, new_position: usize) {
        self.steps += if self.position == new_position {
            RAINBOW_PATTERN_LEN
        } else {
            (RAINBOW_PATTERN_LEN + new_position - self.position) % RAINBOW_PATTERN_LEN
        };
        self.position = new_position;
    }

    fn move_multiple_times(&mut self, new_position: usize, n: usize) {
        if n == 0 {
            return;
        }
        self.move_to(new_position);
        self.steps += (n - 1) * RAINBOW_PATTERN_LEN;
    }
}

fn get_rainbow_index_by_byte(b: u8) -> usize {
    b"roygbv"
        .into_iter()
        .find_position(|x| **x == b)
        .map(|(p, _)| p)
        .unwrap()
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let mut state = State::new();

    for b in file_content.trim().as_bytes() {
        state.move_to(get_rainbow_index_by_byte(*b));
    }

    state.steps
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut counts = [0; RAINBOW_PATTERN_LEN];
    for i in file_content.trim().as_bytes() {
        counts[get_rainbow_index_by_byte(*i)] += 1;
    }

    let mut state = State::new();

    for b in std::iter::once(0).chain((1..RAINBOW_PATTERN_LEN).rev()) {
        state.move_multiple_times(b, counts[b]);
    }

    state.steps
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
