use std::{
    collections::{HashSet, VecDeque},
    convert::Infallible,
    str::FromStr,
};

use advent_utils::{
    define_ascii_debug,
    glam::IVec2,
    grid::{Grid, NonDiagonal, ToAsciiChar},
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

define_ascii_debug!(Cell);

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
    min_distances: Grid<usize>,
}

impl FromStr for Region {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Region::from(
            parse::ascii_grid(s.trim()).map(|x, _| Cell::from_repr(*x).unwrap()),
        ))
    }
}

#[derive(Eq, PartialEq, Clone)]
struct Part2State {
    robots: Vec<IVec2>,
}
impl std::hash::Hash for Part2State {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        for r in &self.robots {
            r.hash(state);
        }
    }
}
impl Part2State {
    fn move_robots(&self, region: &Region, dir: IVec2) -> Part2State {
        debug_assert!(
            self.robots
                .iter()
                .copied()
                .array_combinations::<2>()
                .all(|res| { res[0].distance_squared(res[1]) > 1 })
        );

        // tracing::info!(?dir, "start movement");
        let mut res = self.clone();
        // res.print(region);
        res.move_robots_mut(region, dir);
        // tracing::info!(?dir, "end movement");
        // res.print(region);
        res
    }
    fn move_robots_mut(&mut self, region: &Region, dir: IVec2) {
        debug_assert!(
            self.robots
                .iter()
                .copied()
                .array_combinations::<2>()
                .all(|res| { res[0].distance_squared(res[1]) > 1 })
        );
        for r in self.robots.iter_mut() {
            // if region.get(*r).is_shelter() {
            //     // tracing::info!(?r, "not moving");
            //     continue;
            // }
            let next_pos = *r + dir;
            let next_cell = region.get(next_pos);

            if matches!(next_cell, Cell::Path | Cell::Shelter | Cell::Robot) {
                *r = next_pos;
            }
        }
    }

    fn is_finished(&self, region: &Region) -> bool {
        self.robots.iter().all(|x| region.get(*x).is_shelter())
    }

    fn heuristic(&self, region: &Region) -> usize {
        self.robots
            .iter()
            .copied()
            .map(|p| region.min_distances.get_copy(p).unwrap_or(usize::MAX))
            .max()
            .unwrap()
    }
}

impl Region {
    fn get(&self, pos: IVec2) -> Cell {
        self.grid.get_copy(pos).unwrap_or(Cell::Crystal)
    }

    fn get_part2_instructions(&self) -> usize {
        let start = Part2State {
            robots: self.robots.iter().copied().collect(),
        };

        let (_, n) = pathfinding::prelude::astar(
            &start,
            |s| NonDiagonal::directions().map(|d| (s.move_robots(self, d), 1)),
            {
                let region = self.clone();
                move |s| s.heuristic(&region)
            },
            |s| s.is_finished(self),
        )
        .unwrap();

        n
    }

    fn calculate_min_distances(
        grid: &Grid<Cell>,
        shelters: impl Iterator<Item = IVec2>,
    ) -> Grid<usize> {
        let mut min_distance = grid.map(|_, _| usize::MAX);

        let mut to_visit = shelters.map(|p| (p, 0)).collect::<VecDeque<_>>();

        while let Some((pos, steps)) = to_visit.pop_front() {
            if min_distance.get_copy(pos).unwrap() != usize::MAX {
                continue;
            }
            min_distance.set(pos, steps);
            for d in NonDiagonal::directions() {
                let next_pos = pos + d;
                let next_cell = grid.get_copy(next_pos).unwrap_or(Cell::Crystal);
                match next_cell {
                    Cell::Path => to_visit.push_back((next_pos, steps + 1)),
                    Cell::Shelter => to_visit.push_back((next_pos, steps + 1)),
                    Cell::Crystal => {}
                    Cell::Robot => unreachable!(),
                }
            }
        }

        min_distance
    }

    fn get_part1_instructions(&self) -> usize {
        self.robots
            .iter()
            .copied()
            .map(|r| self.min_distances.get_copy(r).unwrap())
            .sum()
    }
}

impl From<Grid<Cell>> for Region {
    fn from(value: Grid<Cell>) -> Self {
        let robots = value
            .entries_copy()
            .filter_map(|(p, x)| x.is_robot().then_some(p))
            .collect();

        let shelters: HashSet<IVec2> = value
            .entries_copy()
            .filter_map(|(p, x)| x.is_shelter().then_some(p))
            .collect();

        let grid = value.map(|x, _| match *x {
            Cell::Robot => Cell::Path,
            x => x,
        });

        let min_distances = Self::calculate_min_distances(&grid, shelters.iter().copied());

        Self {
            robots,
            min_distances,
            grid,
        }
    }
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    file_content
        .trim()
        .split("\n\n")
        .map(|region| region.parse::<Region>().unwrap().get_part1_instructions())
        .product()
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    file_content
        .trim()
        .split("\n\n")
        .map(|region| {
            Region::from(parse::ascii_grid(region.trim()).map(|x, _| Cell::from_repr(*x).unwrap()))
        })
        .map(|region| region.get_part2_instructions())
        .product()
}

#[cfg(test)]
mod tests {
    use crate::day10::{Part2State, Region};

    use super::{part1, part2};
    use advent_utils::glam::IVec2;
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");

    #[rstest]
    #[case::example(EXAMPLE, 0, "RRRRDLLLLDDDDRRUURRDD")]
    #[case::example(EXAMPLE, 1, "DDRRRRDDLLDRDRRR")]
    #[case::example(EXAMPLE, 2, "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD")]
    fn test_state(#[case] input: &str, #[case] region_index: usize, #[case] program: &str) {
        use std::str::FromStr;

        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        let region = input
            .split("\n\n")
            .skip(region_index)
            .map(|line| Region::from_str(line).unwrap())
            .next()
            .unwrap();

        let mut state = Part2State {
            robots: region.robots.iter().copied().collect(),
        };
        for c in program.chars() {
            match c {
                'R' => {
                    state.move_robots_mut(&region, IVec2::X);
                }
                'D' => {
                    state.move_robots_mut(&region, IVec2::Y);
                }
                'L' => {
                    state.move_robots_mut(&region, IVec2::NEG_X);
                }
                'U' => {
                    state.move_robots_mut(&region, IVec2::NEG_Y);
                }
                _ => unreachable!("{c}"),
            }
        }

        assert!(state.is_finished(&region))
    }

    #[rstest]
    #[case::example(EXAMPLE, "48384")]
    #[case::actual(ACTUAL, "74370816000")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "11424")]
    #[case::actual(ACTUAL, "1357600200")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
