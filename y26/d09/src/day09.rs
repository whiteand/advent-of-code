use advent_utils::glam::IVec2;
use advent_utils::math::PerNonDiagonalDirection;
use advent_utils::{grid::Grid, parse::ascii_grid};
use itertools::Itertools;
use strum::FromRepr;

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

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", char::from(*self as u8))
    }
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
    fn connects(self) -> Option<[IVec2; 2]> {
        match self {
            Cell::Obstruction => None,
            Cell::Damaged => None,
            Cell::Vertical => Some([IVec2::NEG_Y, IVec2::Y]),
            Cell::Horizontal => Some([IVec2::NEG_X, IVec2::X]),
            Cell::BottomRight => Some([IVec2::Y, IVec2::X]),
            Cell::BottomLeft => Some([IVec2::Y, IVec2::NEG_X]),
            Cell::TopRight => Some([IVec2::NEG_Y, IVec2::X]),
            Cell::TopLeft => Some([IVec2::NEG_Y, IVec2::NEG_X]),
        }
    }
}

fn position_factor(v: IVec2) -> usize {
    (1 + v.y + v.x * 1000) as usize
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
    let mut grid = ascii_grid(file_content);

    loop {
        let mut updates = 0;
        updates += infer_grid_elements(&mut grid);
        println!("{}", grid.render_ascii());
        if updates == 0 {
            break;
        }
    }

    grid.entries_copy()
        .map(|(p, x)| position_factor(p) as usize * Cell::from_repr(x).unwrap().cost())
        .sum()
}

fn infer_grid_elements(grid: &mut Grid<u8>) -> usize {
    let mut added = 0;
    let empty_coords = grid
        .entries_copy()
        .filter_map(|(p, x)| match Cell::from_repr(x).unwrap() {
            Cell::Damaged => Some(p),
            _ => None,
        })
        .collect_vec();
    for p in empty_coords {
        let cannot_visit = PerNonDiagonalDirection::from_fn(|dx| {
            match grid.get_copy(p + dx).and_then(|x| Cell::from_repr(x)) {
                None => true,
                Some(Cell::Obstruction) => true,
                Some(Cell::Damaged) => false,
                Some(x) => !x.connects().is_some_and(|y| y.contains(&(-dx))),
            }
        });

        let inferred_cell: Option<Cell> = match cannot_visit.all().map(|x| x.1) {
            [true, true, true, _] => None,
            [true, true, _, true] => None,
            [true, _, true, true] => None,
            [_, true, true, true] => None,
            [true, false, false, true] => Some(Cell::BottomRight),
            [true, false, true, false] => Some(Cell::Horizontal),
            [true, true, false, false] => Some(Cell::BottomLeft),
            [false, true, false, true] => Some(Cell::Vertical),
            [false, true, true, false] => Some(Cell::TopLeft),
            [false, false, true, true] => Some(Cell::TopRight),
            _ => None,
        };
        if let Some(inferred_cell) = inferred_cell {
            grid.set(p, inferred_cell as u8);
            added += 1;
            // tracing::info!(?p, ?inferred_cell, "Inserting");
            // println!("Grid after single iteration:\n{}", grid.render_ascii());
            continue;
        }

        let should_visit = PerNonDiagonalDirection::from_fn(|dx| {
            match grid.get_copy(p + dx).and_then(|x| Cell::from_repr(x)) {
                None => false,
                Some(Cell::Obstruction) => false,
                Some(Cell::Damaged) => false,
                Some(x) => x.connects().is_some_and(|y| y.contains(&(-dx))),
            }
        });

        let inferred_cell: Option<Cell> = match should_visit.all().map(|x| x.1) {
            [true, true, true, _] => unreachable!(),
            [true, true, _, true] => unreachable!(),
            [true, _, true, true] => unreachable!(),
            [_, true, true, true] => unreachable!(),
            [true, true, false, false] => Some(Cell::TopRight),
            [true, false, true, false] => Some(Cell::Vertical),
            [true, false, false, true] => Some(Cell::TopLeft),
            [false, true, true, false] => Some(Cell::BottomRight),
            [false, true, false, true] => Some(Cell::Horizontal),
            [false, false, true, true] => Some(Cell::BottomLeft),
            _ => None,
        };
        if let Some(inferred_cell) = inferred_cell {
            grid.set(p, inferred_cell as u8);
            added += 1;
            // tracing::info!(?p, ?inferred_cell, "Inserting");
            // println!("Grid after single iteration:\n{}", grid.render_ascii());
            continue;
        }
    }
    added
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
