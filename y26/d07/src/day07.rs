use std::cmp::Ordering;
use std::collections::HashMap;

use advent_utils::glam::IVec2;
use advent_utils::math::{Equations, Rat};
use advent_utils::{rat, winnow};
use itertools::Itertools;
use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

#[derive(Debug, Eq, Copy, Clone)]
enum Position {
    At(IVec2),
    IsBetween(NodeIndex, NodeIndex),
}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::At(l0), Self::At(r0)) => l0 == r0,
            (Self::IsBetween(l0, l1), Self::IsBetween(r0, r1)) => {
                (l0 == r0 && l1 == r1) || (l0 == r1 && l1 == r0)
            }
            _ => false,
        }
    }
}

impl std::cmp::PartialOrd for Position {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        match (self, other) {
            (Position::At(_), Position::IsBetween(_, _)) => Some(Ordering::Less),
            (Position::IsBetween(_, _), Position::At(_)) => Some(Ordering::Greater),
            _ => None,
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Position::At(v) => write!(f, "{},{}", v.x, v.y),
            Position::IsBetween(a, b) => write!(f, "(${a:?} <-> ${b:?})"),
        }
    }
}

struct Node<'t> {
    name: &'t str,
    position: Vec<Position>,
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)?;
        for p in &self.position {
            write!(f, "at {p:?}")?;
        }

        Ok(())
    }
}

struct CoordGraph<'t> {
    graph: petgraph::graph::DiGraph<Node<'t>, IVec2>,
    node_id_by_name: HashMap<&'t str, NodeIndex>,
}

impl<'t> CoordGraph<'t> {
    fn get_position_by_name(&mut self, name: &str) -> Option<IVec2> {
        let node_id = self.get_node_index_by_name(name)?;
        self.get_position(node_id)
    }

    fn get_position(&mut self, node_index: NodeIndex) -> Option<IVec2> {
        for p in self.graph.node_weight(node_index)?.position.iter().copied() {
            match p {
                Position::At(p) => {
                    return Some(p);
                }
                Position::IsBetween(a, b) => {
                    let a_pos = self.get_position(a)?;
                    let b_pos = self.get_position(b)?;
                    let pos = (a_pos + b_pos) / 2;
                    self.set_pos(node_index, pos);
                    return Some(pos);
                }
            }
        }

        for (target, diff) in self
            .graph
            .edges(node_index)
            .map(|e| (e.target(), *e.weight()))
            .collect_vec()
        {
            if let Some(p) = self.get_position(target) {
                let pos = p + diff;
                self.set_pos(node_index, pos);
                return Some(pos);
            }
        }

        None
    }

    fn set_pos(&mut self, node_index: NodeIndex, pos: IVec2) {
        let position = &mut self.graph.node_weight_mut(node_index).unwrap().position;
        let prev_position = position.iter().find_map(|x| match x {
            Position::At(ivec2) => Some(*ivec2),
            _ => None,
        });

        if let Some(prev_position) = prev_position {
            if prev_position == pos {
                return;
            }
            unreachable!()
        }

        position.push(Position::At(pos));
        let n = position.len();
        position.swap(0, n - 1);
    }

    fn calculate_all_positions(&mut self) {
        let node_index_to_var_index = self
            .graph
            .node_indices()
            .enumerate()
            .map(|(i, ind)| (ind, 2 * i))
            .collect::<HashMap<_, _>>();
        let vars_len = node_index_to_var_index.len() * 2 + 1;
        let free_var_index = vars_len - 1;

        let mut lefts: Vec<Vec<Rat>> = Vec::with_capacity(node_index_to_var_index.len() + 1);
        let mut rights: Vec<Rat> = Vec::with_capacity(vars_len);
        // free var eq
        {
            let mut left = vec![rat!(0); vars_len];
            left[free_var_index] = rat!(1);
            lefts.push(left);
            rights.push(rat!(1));
        }

        for node_index in self.graph.node_indices() {
            let weight = self.graph.node_weight(node_index).unwrap();
            let px_index = node_index_to_var_index.get(&node_index).copied().unwrap();
            let py_index = px_index + 1;
            if weight.position.is_empty() {
                for (target, distance) in self
                    .graph
                    .edges_directed(node_index, petgraph::Direction::Outgoing)
                    .map(|x| (x.target(), *x.weight()))
                {
                    let target_x_index = node_index_to_var_index.get(&target).copied().unwrap();
                    let target_y_index = target_x_index + 1;
                    {
                        let mut lefts_x = vec![rat!(0); vars_len];
                        // p - target - diff = 0
                        lefts_x[target_x_index] = rat!(-1);
                        lefts_x[free_var_index] = rat!(-distance.x);
                        lefts_x[px_index] = rat!(1);

                        lefts.push(lefts_x);
                        rights.push(rat!(0));
                    }
                    {
                        let mut lefts_y = vec![rat!(0); vars_len];
                        // p - target - diff = 0
                        lefts_y[target_y_index] = rat!(-1);
                        lefts_y[free_var_index] = rat!(-distance.y);
                        lefts_y[py_index] = rat!(1);

                        lefts.push(lefts_y);
                        rights.push(rat!(0));
                    }
                }
            } else {
                for p in weight.position.iter().copied() {
                    match p {
                        Position::At(p) => {
                            {
                                let mut lefts_x = vec![rat!(0); vars_len];
                                lefts_x[px_index] = rat!(1);
                                lefts_x[free_var_index] = rat!(-p.x);
                                lefts.push(lefts_x);
                                rights.push(rat!(0));
                            }

                            {
                                let mut lefts_y = vec![rat!(0); vars_len];
                                lefts_y[py_index] = rat!(1);
                                lefts_y[free_var_index] = rat!(-p.y);
                                lefts.push(lefts_y);
                                rights.push(rat!(0));
                            }
                        }
                        Position::IsBetween(a, b) => {
                            let ax_index = node_index_to_var_index.get(&a).copied().unwrap();
                            let ay_index = ax_index + 1;
                            let bx_index = node_index_to_var_index.get(&b).copied().unwrap();
                            let by_index = bx_index + 1;

                            {
                                let mut lefts_x = vec![rat!(0); vars_len];
                                lefts_x[px_index] = rat!(1);
                                lefts_x[ax_index] = rat!(-1, 2u128);
                                lefts_x[bx_index] = rat!(-1, 2u128);
                                lefts.push(lefts_x);
                                rights.push(rat!(0));
                            }

                            {
                                let mut lefts_y = vec![rat!(0); vars_len];
                                lefts_y[py_index] = rat!(1);
                                lefts_y[ay_index] = rat!(-1, 2u128);
                                lefts_y[by_index] = rat!(-1, 2u128);
                                lefts.push(lefts_y);
                                rights.push(rat!(0));
                            }
                        }
                    }
                }
            }
        }
        let mut lefts_mut = lefts
            .iter_mut()
            .map(|left| left.as_mut_slice())
            .collect_vec();

        let equations = Equations {
            lefts: &mut lefts_mut,
            rights: &mut rights,
        };

        equations.solve().unwrap();

        dbg!(rights);
    }

    fn get_node_index_by_name(&self, name: &str) -> Option<NodeIndex> {
        self.node_id_by_name.get(name).copied()
    }
}

fn parse_graph(file_content: &str) -> winnow::Result<CoordGraph<'_>> {
    use winnow::ascii::dec_int;
    use winnow::prelude::*;

    let mut graph = petgraph::graph::DiGraph::new();

    let mut parse_id = winnow::ascii::alphanumeric1;

    // A is at 10606,13707
    // E is at 10379,13888
    // F is at 9960,13817

    let parse_at = winnow::combinator::preceded(
        "at ",
        winnow::combinator::separated_pair(dec_int, ',', dec_int)
            .map(|(x, y)| PositionDefinition::At(IVec2::new(x, y))),
    );
    // SHOVEL is between F and C
    // D is between E and B
    let parse_between = winnow::combinator::preceded(
        "between ",
        winnow::combinator::separated_pair(parse_id, " and ", parse_id)
            .map(|(x, y)| PositionDefinition::Between(x, y)),
    );

    // B is +17,-161 from A
    // C is -91,+60 from D
    // G is +0,-0 from H

    let parse_distance = winnow::combinator::separated_pair(
        winnow::combinator::separated_pair(
            winnow::combinator::alt(("-0".value(0i32), "+0".value(0i32), dec_int)),
            ',',
            winnow::combinator::alt(("-0".value(0i32), "+0".value(0i32), dec_int)),
        )
        .map(|(x, y)| IVec2::new(x, y)),
        " from ",
        parse_id,
    )
    .map(|(diff, id)| PositionDefinition::Distance(id, diff));

    let mut parse_position_definition =
        winnow::combinator::alt((parse_at, parse_between, parse_distance));

    #[derive(Debug)]
    enum PositionDefinition<'t> {
        At(IVec2),
        Between(&'t str, &'t str),
        Distance(&'t str, IVec2),
    }

    let mut node_id_by_name: HashMap<&str, NodeIndex> = Default::default();

    macro_rules! get_node_id {
        ($id:expr) => {
            match node_id_by_name.get($id) {
                Some(node_id) => *node_id,
                None => {
                    let node_id = graph.add_node(Node {
                        name: $id,
                        position: Vec::new(),
                    });

                    node_id_by_name.insert($id, node_id);

                    node_id
                }
            }
        };
    }

    for mut line in file_content.trim().lines() {
        let id = parse_id.parse_next(&mut line)?;
        " is ".parse_next(&mut line)?;

        let definition = parse_position_definition.parse_next(&mut line)?;

        assert_eq!(line, "");

        let node_id = get_node_id!(id);

        match definition {
            PositionDefinition::At(ivec2) => {
                let position = &mut graph.node_weight_mut(node_id).unwrap().position;
                position.push(Position::At(ivec2));
                position.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            }
            PositionDefinition::Between(a, b) => {
                let a_id = get_node_id!(a);
                let b_id = get_node_id!(b);
                // graph.add_edge(node_id, a_id, Position::IsBetween);
                // graph.add_edge(node_id, b_id, Position::IsBetween);
                let position = &mut graph.node_weight_mut(node_id).unwrap().position;
                position.push(Position::IsBetween(a_id, b_id));
                position.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            }
            PositionDefinition::Distance(a, distance) => {
                let a_id = get_node_id!(a);

                graph.add_edge(node_id, a_id, distance);
            }
        }
    }

    Ok(CoordGraph {
        graph,
        node_id_by_name,
    })
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    let position = graph.get_position_by_name("SHOVEL").unwrap();
    format!("{},{}", position.x, position.y)
}
#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    graph.calculate_all_positions();
    let position = graph.get_position_by_name("X").unwrap();
    format!("{},{}", position.x, position.y)
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "10185,13797")]
    #[case::actual(ACTUAL, "15286,14726")]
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
