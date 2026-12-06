use advent_utils::math::Rat;
use std::collections::{HashMap, VecDeque};

use advent_utils::{glam::IVec2, grid::Grid, math::solve_system, winnow};

pub const PART2_KNOWN: [(usize, IVec2); 3] = [
    (1, IVec2::new(47, 30)),
    (2, IVec2::new(29, 59)),
    (3, IVec2::new(56, 35)),
];

struct Light {
    id: usize,
    connected_to: Vec<usize>,
}

impl std::fmt::Debug for Light {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}:", self.id)?;
        for (i, x) in self.connected_to.iter().copied().enumerate() {
            if i > 0 {
                write!(f, ",")?;
            }
            write!(f, "{}", x)?;
        }
        write!(f, "]")
    }
}

#[derive(Default)]
struct Graph {
    connected_to: HashMap<usize, Vec<usize>>,
}

impl Graph {
    fn connect(&mut self, src: usize, dst: impl Iterator<Item = usize>) {
        for d in dst {
            self.add_link_to(src, d);
            self.add_link_to(d, src);
        }
    }
    fn add_link_to(&mut self, src: usize, dst: usize) {
        let connected_to = self.connected_to.entry(src).or_default();
        if !connected_to.contains(&dst) {
            connected_to.push(dst);
        }
    }
    fn edges(&self, src: usize) -> Option<&[usize]> {
        match self.connected_to.get(&src) {
            Some(x) => Some(x.as_slice()),
            None => None,
        }
    }

    fn get_distances_to(&self, corner: usize) -> HashMap<usize, usize> {
        let mut res = HashMap::with_capacity(self.connected_to.len());

        res.insert(corner, 0);

        let mut to_visit = VecDeque::with_capacity(self.connected_to.len());

        to_visit.extend(self.edges(corner).unwrap().iter().map(|x| (*x, 1)));

        while let Some((p, distance)) = to_visit.pop_front() {
            if res.contains_key(&p) {
                continue;
            }
            res.insert(p, distance);
            to_visit.extend(self.edges(p).unwrap().iter().map(|x| (*x, distance + 1)));
        }

        res
    }

    fn get_corners(&self) -> impl Iterator<Item = (usize, &[usize])> {
        self.connected_to
            .iter()
            .map(|(node, edges)| (*node, edges.as_slice()))
            .filter(|(_, edges)| edges.len() <= 2)
    }

    fn get_next_corner(&self, corner: usize) -> Option<(usize, usize)> {
        let first = self.edges(corner).and_then(|x| x.first()).copied()?;

        let mut last = corner;
        let mut current = first;
        let mut distance_to_current = 1;

        loop {
            let current_neighbours = self.edges(current).unwrap();
            assert!(current_neighbours.len() <= 3);
            let Some(next_step) = current_neighbours
                .iter()
                .copied()
                .find(|x| self.edges(*x).unwrap().len() <= 3 && *x != last)
            else {
                return Some((current, distance_to_current));
            };
            last = current;
            current = next_step;
            distance_to_current += 1;

            if self.edges(current).is_some_and(|x| x.len() == 2) {
                return Some((current, distance_to_current));
            }
        }
    }

    fn resolve_grid(&self) -> Grid<Option<usize>> {
        let mut positions: HashMap<usize, IVec2> = Default::default();
        let Some(corner_a) = self.get_corners().map(|(node, _)| node).next() else {
            return Grid::new(IVec2::ZERO, None);
        };
        positions.insert(corner_a, IVec2::ZERO);

        let Some((corner_b, distance_from_a_to_b)) = self.get_next_corner(corner_a) else {
            return Grid::from_iter(std::iter::once(std::iter::once(Some(corner_a))));
        };

        let [distance_to_a, distance_to_b] = [corner_a, corner_b].map(|c| self.get_distances_to(c));

        for p in self.connected_to.keys().copied() {
            let Some(x_plus_y) = distance_to_a.get(&p).copied() else {
                continue;
            };

            let Some(distance_from_a_to_be_minus_x_plus_y) = distance_to_b.get(&p).copied() else {
                continue;
            };

            let y = (x_plus_y + distance_from_a_to_be_minus_x_plus_y - distance_from_a_to_b) / 2;
            let x = x_plus_y - y;

            positions.insert(p, IVec2::new(x as i32, y as i32));
        }

        let size = positions.values().copied().reduce(|a, b| a.max(b)).unwrap() + IVec2::splat(1);

        let mut grid = Grid::new(size, None);

        for (id, v) in positions {
            grid.set(v, Some(id));
        }

        grid
    }
}

fn parse_lights(mut file_content: &str) -> winnow::Result<Graph> {
    use winnow::ascii::*;
    use winnow::prelude::*;

    let parse_connected_to =
        winnow::combinator::separated(1.., winnow::ascii::dec_uint::<_, usize, _>, ',');
    let parse_light =
        winnow::combinator::separated_pair(winnow::ascii::dec_uint, '-', parse_connected_to)
            .map(|(id, connected_to): (usize, Vec<_>)| Light { id, connected_to });
    let mut parse_lights = winnow::combinator::separated(0.., parse_light, newline);

    let lights: Vec<_> = parse_lights.parse_next(&mut file_content)?;

    let mut res = Graph::default();

    for l in lights {
        res.connect(l.id, l.connected_to.iter().copied());
    }

    Ok(res)
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let grid = parse_lights(file_content).unwrap().resolve_grid();
    let middle = grid.size() / 2;
    grid.get(middle).copied().flatten().unwrap()
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str, known_ids: [(usize, IVec2); 3], expected_id: usize) -> (Rat, Rat) {
    let grid = parse_lights(file_content).unwrap().resolve_grid();

    let [p1, p2, p3, relative_position_of_expected_id] =
        [known_ids[0].0, known_ids[1].0, known_ids[2].0, expected_id].map(|id| {
            grid.entries_copy()
                .find(|x| x.1 == Some(id))
                .map(|(p, _)| p)
                .unwrap()
        });
    let [e1, e2, e3] = known_ids.map(|x| x.1);

    let res = solve_system(
        [
            [p1.x, p1.y, 1, 0, 0, 0],
            [p2.x, p2.y, 1, 0, 0, 0],
            [p3.x, p3.y, 1, 0, 0, 0],
            [0, 0, 0, p1.x, p1.y, 1],
            [0, 0, 0, p2.x, p2.y, 1],
            [0, 0, 0, p3.x, p3.y, 1],
        ]
        .map(|x| x.map(Rat::from)),
        [e1.x, e2.x, e3.x, e1.y, e2.y, e3.y].map(Rat::from),
    )
    .unwrap();

    let x = Rat::from(relative_position_of_expected_id.x) * res[0]
        + Rat::from(relative_position_of_expected_id.y) * res[1]
        + res[2];
    let y = Rat::from(relative_position_of_expected_id.x) * res[3]
        + Rat::from(relative_position_of_expected_id.y) * res[4]
        + res[5];

    (x, y)
}

#[cfg(test)]
mod tests {
    use crate::day06::PART2_KNOWN;

    use super::{part1, part2};
    use advent_utils::glam::IVec2;
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "6")]
    #[case::actual(ACTUAL, "1315")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, [(1, IVec2::new(11, 20)), (2, IVec2::new(10,  22)), (3, IVec2::new(12, 20))], 7, "12,22")]
    #[case::actual(ACTUAL, PART2_KNOWN, 2026, "33,51")]
    fn test_part2(
        #[case] input: &str,
        #[case] known_positions: [(usize, IVec2); 3],
        #[case] expected_id: usize,
        #[case] expected: &str,
    ) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        let (x, y) = part2(input, known_positions, expected_id);
        assert_eq!(format!("{x:?},{y:?}"), expected);
    }
}
