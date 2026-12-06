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

fn resolve_edge(
    graph: &LightGraph,
    origin: NodeIndex,
    unit: NodeIndex,
    unit_pos: IVec2,
    increment: IVec2,
    resolved_positions: &mut HashMap<NodeIndex, IVec2>,
) {
    let mut prev = origin;
    let mut current = unit;
    let mut current_pos = unit_pos;
    loop {
        let (next_neighbour, edges) = graph
            .edges(current)
            .map(|x| x.target())
            .flat_map(|x| {
                if x == prev {
                    return None;
                }
                let edges = graph.edges(x).count();
                (edges <= 3).then_some((x, edges))
            })
            .collect_array::<1>()
            .map(|x| x[0])
            .unwrap();

        let next_neighbour_pos = current_pos + increment;

        debug_assert!(!resolved_positions.contains_key(&next_neighbour));

        resolved_positions.insert(next_neighbour, next_neighbour_pos);

        prev = current;
        current = next_neighbour;
        current_pos = next_neighbour_pos;

        // reached corner
        if edges == 2 {
            break;
        }
    }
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

    resolved_positions.insert(corner_a, IVec2::ZERO);

    let (x, y) = {
        let mut corner_a_neighbours_it = graph.edges(corner_a).map(|e| e.target());
        let x = safe_unwrap!(corner_a_neighbours_it.next());
        let Some(y) = corner_a_neighbours_it.next() else {
            resolved_positions.insert(x, IVec2::X);
            // Only a single line starting from origin goes horizontally;
            resolve_edge(
                graph,
                corner_a,
                x,
                IVec2::X,
                IVec2::X,
                &mut resolved_positions,
            );
            return resolved_positions;
        };
        assert_eq!(corner_a_neighbours_it.next(), None);

        (x, y)
    };

    resolved_positions.insert(x, IVec2::X);
    resolved_positions.insert(y, IVec2::Y);

    resolve_edge(
        graph,
        corner_a,
        x,
        IVec2::X,
        IVec2::X,
        &mut resolved_positions,
    );

    resolve_edge(
        graph,
        corner_a,
        y,
        IVec2::Y,
        IVec2::Y,
        &mut resolved_positions,
    );

    for x in pathfinding::prelude::bfs_reach(corner_a, |id| graph.edges(*id).map(|e| e.target())) {
        if resolved_positions.contains_key(&x) {
            continue;
        }
        let [dx, dy] = graph
            .neighbors_undirected(x)
            .flat_map(|x| resolved_positions.get(&x).copied())
            .collect_array::<2>()
            .unwrap();
        let prev = dx.min(dy);
        let resolved = prev + IVec2::splat(1);
        resolved_positions.insert(x, resolved);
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
    let [e1, e2, e3] = known_ids.as_array::<3>().unwrap().map(|x| x.1);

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
    use crate::prolog::parse_prolog;

    use super::{part1, part2};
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
        let (_, _, input) = parse_prolog(input);
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "12,22")]
    #[case::actual(ACTUAL, "33,51")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        let (known, expected_id, input) = parse_prolog(input);
        let (x, y) = part2(input, known, expected_id);
        assert_eq!(format!("{x:?},{y:?}"), expected);
    }
}
