#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let instructions_with_repeats = parse_instructions(file_content).map(|pos| (pos, 1));
    get_steps(instructions_with_repeats)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    get_steps(get_best_instructions_with_repeats(
        parse_instructions(file_content).collect(),
    ))
}

fn parse_instructions(file_content: &str) -> impl Iterator<Item = Color> {
    file_content
        .trim()
        .as_bytes()
        .into_iter()
        .copied()
        .map(|b| Color::try_from(b).unwrap())
}

impl TryFrom<u8> for Color {
    type Error = &'static str;

    fn try_from(b: u8) -> Result<Color, Self::Error> {
        match b {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            _ => Err("Not a color"),
        }
    }
}

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn all() -> [Self; 6] {
        [
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Blue,
            Self::Violet,
        ]
    }
}

fn get_steps(instructions_with_repeats: impl Iterator<Item = (Color, usize)>) -> usize {
    let mut steps: usize = 0;
    let mut current_color = Color::Red;

    for (next_color, repeats) in instructions_with_repeats {
        // Making first transition from `last_pos` to `next_pos`
        steps += Pattern::distance_between(current_color, next_color);

        // Making rest transitions from `next_pos` to next `next_pos`
        steps += (repeats - 1) * Pattern::LENGTH;

        current_color = next_color;
    }

    steps
}

struct Pattern;

impl Pattern {
    const LENGTH: usize = 6;
    fn position_of(color: Color) -> usize {
        match color {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }
    fn distance_between(src: Color, dst: Color) -> usize {
        if src == dst {
            Self::LENGTH
        } else {
            let current = Self::position_of(src);
            let next = Self::position_of(dst);
            (Self::LENGTH + next - current) % Self::LENGTH
        }
    }
}

struct ColorsCounts([usize; Pattern::LENGTH]);

impl ColorsCounts {
    fn get(&self, color: Color) -> usize {
        self.0[color as usize]
    }
}

impl FromIterator<Color> for ColorsCounts {
    fn from_iter<T: IntoIterator<Item = Color>>(iter: T) -> Self {
        let mut res = [0usize; Pattern::LENGTH];
        for i in iter {
            res[i as usize] += 1;
        }
        Self(res)
    }
}

fn get_best_instructions_with_repeats(
    instruction_count: ColorsCounts,
) -> impl Iterator<Item = (Color, usize)> {
    [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ]
    .into_iter()
    .flat_map(move |color| {
        let n = instruction_count.get(color);
        if n == 0 { None } else { Some((color, n)) }
    })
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
