use advent_utils::math::Rat;
use itertools::Itertools;
use petgraph::{Graph, Undirected, graph::NodeIndex, visit::EdgeRef};
use std::collections::{HashMap, hash_map::Entry};

use advent_utils::{glam::IVec2, grid::Grid, math::solve_system};

pub const PART2_KNOWN: [(usize, IVec2); 3] = [
    (1, IVec2::new(47, 30)),
    (2, IVec2::new(29, 59)),
    (3, IVec2::new(56, 35)),
];

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let grid = parse_grid(file_content);
    let middle = grid.size() / 2;
    grid.get(middle).copied().flatten().unwrap()
}

type LightGraph<N = usize> = Graph<N, (), Undirected, u32>;

fn parse_graph(file_content: &str) -> LightGraph {
    let mut graph = petgraph::graph::Graph::with_capacity(file_content.len(), file_content.len());

    let mut light_id_to_node_id = HashMap::<usize, NodeIndex>::with_capacity(file_content.len());

    macro_rules! resolve_node_id {
        ($light_id:expr) => {{
            let x = $light_id;
            match light_id_to_node_id.entry(x) {
                Entry::Occupied(o) => *o.get(),
                Entry::Vacant(v) => *v.insert(graph.add_node(x)),
            }
        }};
    }

    for line in file_content.lines() {
        let mut nums_it = advent_utils::parse::nums::<usize>(line);
        let light_id = nums_it.next().expect("expected light id");

        let light_node_id = resolve_node_id!(light_id);

        for connected_light_id in nums_it {
            let connected_light_node_id = resolve_node_id!(connected_light_id);
            graph.add_edge(light_node_id, connected_light_node_id, ());
        }
    }

    graph
}

fn resolve_positions(graph: &LightGraph) -> HashMap<NodeIndex, IVec2> {
    let mut resolved_positions = HashMap::with_capacity(graph.node_count());

    macro_rules! safe_unwrap {
        ($opt:expr) => {
            match $opt {
                Some(x) => x,
                None => return resolved_positions,
            }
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

    let (x, y) = {
        let mut corner_a_neighbours_it = graph.edges(corner_a).map(|e| e.target());
        let Some(x) = corner_a_neighbours_it.next() else {
            resolved_positions.insert(corner_a, IVec2::ZERO);
            return resolved_positions;
        };
        let Some(y) = corner_a_neighbours_it.next() else {
            todo!();
        };
        assert_eq!(corner_a_neighbours_it.next(), None);

        (x, y)
    };

    resolved_positions.insert(x, IVec2::X);
    resolved_positions.insert(y, IVec2::Y);

    let (corner_b, distance_from_a_to_b) = safe_unwrap!(
        std::iter::successors(Some((corner_a, x, 1usize)), |(prev, current, distance)| {
            graph
                .edges(*current)
                .map(|e| e.target())
                .filter(|target| prev != target && get_edges_count!(*target) <= 3)
                .collect_array::<1>()
                .map(|[a]| (*current, a, distance + 1))
        },)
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
        resolved_positions.insert(p, pos);
    }

    resolved_positions
}

fn parse_grid(file_content: &str) -> Grid<Option<usize>> {
    let graph = parse_graph(file_content);

    let resolved_positions = resolve_positions(&graph);

    let mut grid = Grid::default();

    grid.resize(
        resolved_positions
            .values()
            .copied()
            .reduce(|a, b| a.max(b))
            .unwrap()
            + IVec2::splat(1),
        None,
    );

    for (v, k) in resolved_positions {
        grid.set(k, Some(graph.node_weight(v).copied().unwrap()));
    }

    grid
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str, known_ids: [(usize, IVec2); 3], expected_id: usize) -> (Rat, Rat) {
    let grid = parse_grid(file_content);

    let [p1, p2, p3, grid_coords] = [known_ids[0].0, known_ids[1].0, known_ids[2].0, expected_id]
        .map(|id| {
            grid.entries_copy()
                .find(|x| x.1 == Some(id))
                .map(|(p, _)| p)
                .unwrap()
        });
    let [e1, e2, e3] = known_ids.map(|x| x.1);

    let [xkx, xky, xb] = solve_system(
        [[p1.x, p1.y, 1], [p2.x, p2.y, 1], [p3.x, p3.y, 1]].map(|x| x.map(Rat::from)),
        [e1.x, e2.x, e3.x].map(Rat::from),
    )
    .unwrap();

    let [ykx, yky, yb] = solve_system(
        [[p1.x, p1.y, 1], [p2.x, p2.y, 1], [p3.x, p3.y, 1]].map(|x| x.map(Rat::from)),
        [e1.y, e2.y, e3.y].map(Rat::from),
    )
    .unwrap();

    let [rat_x, rat_y] = grid_coords.to_array().map(Rat::from);

    let x = rat_x * xkx + rat_y * xky + xb;
    let y = rat_x * ykx + rat_y * yky + yb;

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
