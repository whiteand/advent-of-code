use advent_utils::math::Rat;
use itertools::Itertools;
use petgraph::{Graph, Undirected, visit::EdgeRef};
use std::collections::HashMap;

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

fn parse_lights(mut file_content: &str) -> winnow::Result<Vec<Light>> {
    use winnow::ascii::*;
    use winnow::prelude::*;

    let parse_connected_to =
        winnow::combinator::separated(1.., winnow::ascii::dec_uint::<_, usize, _>, ',');
    let parse_light =
        winnow::combinator::separated_pair(winnow::ascii::dec_uint, '-', parse_connected_to)
            .map(|(id, connected_to): (usize, Vec<_>)| Light { id, connected_to });

    let mut parse_lights = winnow::combinator::separated(0.., parse_light, newline);

    parse_lights.parse_next(&mut file_content)
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let lights = parse_lights(file_content).unwrap();
    let grid = resolve_grid(&lights);
    let middle = grid.size() / 2;
    grid.get(middle).copied().flatten().unwrap()
}

fn resolve_grid(lights: &[Light]) -> Grid<Option<usize>> {
    let mut graph: Graph<usize, (), Undirected, _> = petgraph::graph::Graph::new_undirected();

    graph.reserve_edges(lights.len());

    let light_id_to_node_id = lights
        .iter()
        .flat_map(|x| std::iter::once(x.id).chain(x.connected_to.iter().copied()))
        .unique()
        .map(|id| (id, graph.add_node(id)))
        .collect::<HashMap<_, _>>();

    graph.reserve_edges(lights.iter().map(|x| x.connected_to.len()).sum::<usize>());

    for light in lights {
        let src = light_id_to_node_id.get(&light.id).copied().unwrap();
        for connected_id in &light.connected_to {
            let dst = light_id_to_node_id.get(connected_id).copied().unwrap();
            graph.add_edge(src, dst, ());
        }
    }

    let mut grid = Grid::default();

    macro_rules! safe_unwrap {
        ($opt:expr) => {
            match $opt {
                Some(x) => x,
                None => return grid,
            }
        };
    }

    macro_rules! get_light_id {
        ($node_id:expr) => {
            graph.node_weight($node_id).copied().unwrap()
        };
    }

    macro_rules! get_edges_count {
        ($node_id:expr) => {
            graph.edges($node_id).count()
        };
    }

    let corner_a = safe_unwrap!(
        graph
            .node_indices()
            .find(|node_index| get_edges_count!(*node_index) <= 2)
    );

    grid.resize(IVec2::splat(1), Some(get_light_id!(corner_a)));

    let corner_a_neighbour = safe_unwrap!(graph.edges(corner_a).next()).target();

    grid.resize(IVec2::new(2, 1), None);
    grid.set(IVec2::X, Some(get_light_id!(corner_a_neighbour)));

    let (corner_b, distance_from_a_to_b) = safe_unwrap!(
        std::iter::successors(
            Some((corner_a, corner_a_neighbour, 1usize)),
            |(prev, current, distance)| {
                graph
                    .edges(*current)
                    .map(|e| e.target())
                    .filter(|target| prev != target && get_edges_count!(*target) <= 3)
                    .collect_array::<1>()
                    .map(|[a]| (*current, a, distance + 1))
            },
        )
        .map(|(_, current, distance)| (current, distance))
        .take_while_inclusive(|(current, _)| get_edges_count!(*current) >= 3)
        .last()
    );

    let [distance_to_a, distance_to_b] = [corner_a, corner_b].map(|corner| {
        pathfinding::prelude::dijkstra_reach(&corner, |id| {
            graph.edges(*id).map(|e| (e.target(), 1))
        })
        .map(|x| (x.node, x.total_cost))
        .collect::<HashMap<_, _>>()
    });

    let mut resolved_positions = Vec::with_capacity(graph.node_count());

    for p in graph.node_indices() {
        let Some(x_plus_y) = distance_to_a.get(&p).copied() else {
            continue;
        };

        let Some(distance_from_a_to_be_minus_x_plus_y) = distance_to_b.get(&p).copied() else {
            continue;
        };

        let y = (x_plus_y + distance_from_a_to_be_minus_x_plus_y - distance_from_a_to_b) / 2;
        let x = x_plus_y - y;
        let pos = IVec2::new(x as i32, y as i32);
        resolved_positions.push((pos, get_light_id!(p)))
    }

    grid.resize(
        resolved_positions
            .iter()
            .map(|(pos, _)| *pos)
            .reduce(|a, b| a.max(b))
            .unwrap()
            + IVec2::splat(1),
        None,
    );

    for (k, v) in resolved_positions {
        grid.set(k, Some(v));
    }

    grid
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str, known_ids: [(usize, IVec2); 3], expected_id: usize) -> (Rat, Rat) {
    let lights = parse_lights(file_content).unwrap();
    let grid = resolve_grid(&lights);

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
