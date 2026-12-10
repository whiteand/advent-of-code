use std::collections::HashSet;

use advent_utils::{
    glam::IVec2,
    grid::{Grid, ToAsciiChar},
    parse,
};
use derive_more::{Deref, DerefMut, IsVariant};
use itertools::Itertools;
use strum::FromRepr;

#[derive(FromRepr, IsVariant, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
enum InputCell {
    Path = b'.',
    Crystals = b'#',
    Robot = b'@',
    Shelter = b'S',
}

impl ToAsciiChar for InputCell {
    fn to_ascii_char(&self) -> u8 {
        *self as u8
    }
}

#[derive(FromRepr, IsVariant, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
enum Cell {
    Path = b'.',
    Crystals = b'#',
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
                .map(|x, pos| {
                    if self.robots.contains(&pos) {
                        return (InputCell::Robot, colored::Color::Blue);
                    }
                    if self.shelters.contains(&pos) {
                        return (InputCell::Shelter, colored::Color::Yellow);
                    }
                    match x {
                        Cell::Path => (InputCell::Path, colored::Color::Black),
                        Cell::Crystals => (InputCell::Crystals, colored::Color::White),
                    }
                })
                .render_colored_ascii()
        );
    }
}

impl From<Grid<InputCell>> for Region {
    fn from(value: Grid<InputCell>) -> Self {
        let grid = value.map(|x, _| match x {
            InputCell::Path => Cell::Path,
            InputCell::Crystals => Cell::Crystals,
            InputCell::Robot => Cell::Path,
            InputCell::Shelter => Cell::Path,
        });
        let robots = value
            .entries_copy()
            .filter_map(|(p, x)| x.is_robot().then_some(p))
            .collect();

        let shelters = value
            .entries_copy()
            .filter_map(|(p, x)| x.is_shelter().then_some(p))
            .collect();

        Self {
            grid,
            shelters,
            robots,
        }
    }
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let regions = file_content
        .trim()
        .split("\n\n")
        .map(|region| {
            Region::from(
                parse::ascii_grid(region.trim()).map(|x, _| InputCell::from_repr(*x).unwrap()),
            )
        })
        .collect_vec();

    regions[0].print();

    file_content.len()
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
