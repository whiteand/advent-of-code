use std::collections::HashSet;

use advent_utils::{
    glam::IVec2,
    grid::{Grid, ToAsciiChar},
    math::PerNonDiagonalDirection,
    parse,
};
use derive_more::{Deref, DerefMut, IsVariant};
use itertools::Itertools;
use strum::FromRepr;

#[derive(FromRepr, IsVariant, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
enum Cell {
    Path = b'.',
    Crystal = b'#',
    Robot = b'@',
    Shelter = b'S',
}

impl ToAsciiChar for Cell {
    fn to_ascii_char(&self) -> u8 {
        *self as u8
    }
}

#[derive(Deref, DerefMut, Clone)]
struct Region {
    #[deref]
    #[deref_mut]
    grid: Grid<Cell>,
    robots: HashSet<IVec2>,
    shelters: HashSet<IVec2>,
}

impl Region {
    fn print(&self) {
        println!(
            "{}",
            self.grid
                .map(|x, _| {
                    match x {
                        Cell::Robot => (Cell::Robot, colored::Color::Green),
                        Cell::Path => (Cell::Path, colored::Color::Black),
                        Cell::Crystal => (Cell::Crystal, colored::Color::White),
                        Cell::Shelter => (Cell::Shelter, colored::Color::Yellow),
                    }
                })
                .render_colored_ascii()
        );
    }

    fn get(&self, pos: IVec2) -> Cell {
        self.grid.get_copy(pos).unwrap_or(Cell::Crystal)
    }

    fn neighbours(&self, pos: IVec2) -> PerNonDiagonalDirection<Cell> {
        PerNonDiagonalDirection::from_fn(|d| self.get(pos + d))
    }

    fn adjacent_free_tiles(&self, pos: IVec2) -> impl Iterator<Item = IVec2> {
        self.neighbours(pos)
            .all()
            .map(|(a, b)| match b {
                Cell::Path => Some(a),
                Cell::Shelter => Some(a),
                _ => None,
            })
            .into_iter()
            .flatten()
    }

    fn has_shelter_at(&self, pos: IVec2) -> bool {
        self.shelters.contains(&pos)
    }
    fn move_robot(&mut self, old_pos: IVec2, dir: IVec2) -> bool {
        assert!(self.get(old_pos).is_robot());
        let default_tile = if self.has_shelter_at(old_pos) {
            Cell::Shelter
        } else {
            Cell::Path
        };
        self.set(old_pos, default_tile);
        let new_pos = old_pos + dir;
        assert!(self.get(new_pos).is_path() || self.get(new_pos).is_shelter());
        self.set(new_pos, Cell::Robot);
        true
    }

    fn get_part1_instructions(&mut self) -> usize {
        0
    }
}

impl From<Grid<Cell>> for Region {
    fn from(value: Grid<Cell>) -> Self {
        let grid = value.map(|x, _| match x {
            Cell::Path => Cell::Path,
            Cell::Crystal => Cell::Crystal,
            Cell::Robot => Cell::Path,
            Cell::Shelter => Cell::Path,
        });
        let robots = value
            .entries_copy()
            .filter_map(|(p, x)| x.is_robot().then_some(p))
            .collect();

        Self {
            grid,
            robots,
            shelters: value
                .entries_copy()
                .filter_map(|(p, x)| x.is_shelter().then_some(p))
                .collect(),
        }
    }
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    file_content
        .trim()
        .split("\n\n")
        .map(|region| {
            Region::from(parse::ascii_grid(region.trim()).map(|x, _| Cell::from_repr(*x).unwrap()))
        })
        .map(|mut region| region.get_part1_instructions())
        .sum()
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
    #[case::example(EXAMPLE, "0")]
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
