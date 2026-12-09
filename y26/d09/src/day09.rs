use advent_utils::{grid::Grid, parse::ascii_grid};
use strum_macros::FromRepr;

#[derive(Copy, Clone, PartialEq, Eq, FromRepr)]
#[repr(u8)]
enum Cell {
    Obstruction = b'#',
    Damaged = b'.',
    Vertical = b'|',
    Horizontal = b'-',
    BottomRight = b'F',
    BottomLeft = b'7',
    TopRight = b'L',
    TopLeft = b'J',
}

impl Cell {
    fn cost(self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::BottomRight => 5,
            Cell::BottomLeft => 7,
            Cell::TopRight => 11,
            Cell::TopLeft => 13,
        }
    }
}

fn position_factor(row: usize, col: usize) -> usize {
    1 + row + col * 1000
}

// # is an obstruction; no traces can pass through this tile.
// . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
// | is a vertical trace. It connects to the tiles above and below it.
// - is a horizontal trace. It connects to its left and right.
// The last four types of tiles are all corner-shaped traces:
// F connects to the tile below it and the tile to the right.
// 7 connects to the tile below it and the tile to the left.
// L connects to the tile above it and the tile to the right.
// J connects to the tile above it and the tile to the left.

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let grid = ascii_grid(file_content);
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    file_content.len()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "290521")]
    // #[case::actual(ACTUAL, "0")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "0")]
    // #[case::actual(ACTUAL, "0")]
    #[ignore]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
