use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use advent_utils::glam::{IVec2, Vec2};

use advent_utils::rand::Rng;
use advent_utils::winnow;
use itertools::Itertools;
use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

#[derive(Debug, Eq, Copy, Clone)]
enum Position {
    At(IVec2),
    IsBetween(NodeIndex, NodeIndex),
}

fn next_pos(cur: Vec2, target: Vec2, step: f32) -> Vec2 {
    cur + (target - cur) * step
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
    position: Option<IVec2>,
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
    restrictions: Vec<Restriction>,
    calculating: HashSet<NodeIndex>,
}

impl<'t> CoordGraph<'t> {
    fn get_position_by_name(&mut self, name: &str) -> Option<IVec2> {
        let node_id = self.get_node_index_by_name(name)?;
        self.get_position(node_id)
    }

    fn get_node_name(&self, index: NodeIndex) -> &str {
        self.graph.node_weight(index).unwrap().name
    }

    fn get_position(&mut self, node_index: NodeIndex) -> Option<IVec2> {
        // println!("Searching for {}", self.get_node_name(node_index));

        if let Some(p) = self.graph.node_weight(node_index).and_then(|x| x.position) {
            return Some(p);
        }

        macro_rules! find_pos {
            ($a:expr) => {{
                let ind = $a;
                if self.calculating.contains(&ind) {
                    None
                } else {
                    self.calculating.insert(ind);
                    let res = self.get_position(ind);
                    self.calculating.remove(&ind);
                    res
                }
            }};
        }

        self.get_restrictions(node_index);

        for r in self.get_restrictions(node_index).collect_vec() {
            match r {
                Restriction::Difference { a, b, a_minus_b } => {
                    if a == node_index {
                        let Some(b_pos) = find_pos!(b) else {
                            continue;
                        };
                        let pos = b_pos + a_minus_b;
                        self.set_pos(node_index, pos);
                        return Some(pos);
                    }
                    if b == node_index {
                        let Some(a_pos) = find_pos!(a) else {
                            continue;
                        };
                        let pos = a_pos - a_minus_b;
                        self.set_pos(node_index, pos);
                        return Some(pos);
                    }
                }
                Restriction::InBetween { middle, a, b } => {
                    if a == b {
                        unreachable!();
                    }
                    if a == node_index {
                        continue;
                    }
                    if b == node_index {
                        continue;
                    }
                    if middle == node_index {
                        let Some(a_pos) = find_pos!(a) else {
                            continue;
                        };
                        let Some(b_pos) = find_pos!(b) else {
                            continue;
                        };
                        let pos = (a_pos + b_pos) / 2;
                        self.set_pos(node_index, pos);
                        return Some(pos);
                    }
                }
            }
        }

        None
    }

    fn get_restrictions(&self, node_index: NodeIndex) -> impl Iterator<Item = Restriction> {
        self.restrictions.iter().copied().filter(move |x| match x {
            Restriction::Difference { a, b, .. } => *a == node_index || *b == node_index,
            Restriction::InBetween { middle, a, b } => {
                *a == node_index || *b == node_index || *middle == node_index
            }
        })
    }

    fn set_pos(&mut self, node_index: NodeIndex, pos: IVec2) {
        if self
            .graph
            .node_weight(node_index)
            .unwrap()
            .position
            .is_some_and(|p| p != pos)
        {
            unreachable!();
        }
        self.graph.node_weight_mut(node_index).unwrap().position = Some(pos);
    }

    fn get_node_index_by_name(&self, name: &str) -> Option<NodeIndex> {
        self.node_id_by_name.get(name).copied()
    }

    // fn failed_to_find_pos(&self, a: NodeIndex) {
    //     let name = self.graph.node_weight(a).unwrap().name;
    //     println!("Failed to find position of \"{name}\"");
    // }

    fn infer_relations(&mut self) -> usize {
        let mut added = 0;

        let mut betweens = self
            .restrictions
            .iter()
            .copied()
            .filter_map(|r| match r {
                Restriction::InBetween { middle, a, b } => Some((middle, a, b)),
                _ => None,
            })
            .collect_vec();

        betweens.sort_by_key(|x| (x.1, x.2));

        for [(prev_p, prev_a, prev_b), (next_p, next_a, next_b)] in
            betweens.iter().copied().array_combinations::<2>()
        {
            if prev_p != next_p && prev_a == next_a && prev_b == next_b {
                let inc = self.add_equal(prev_p, next_p);
                added += inc;
                if inc > 0 {
                    println!(
                        "{} and {} are both between {} and {} => {} = {}",
                        self.get_node_name(prev_p),
                        self.get_node_name(next_p),
                        self.get_node_name(next_a),
                        self.get_node_name(next_b),
                        self.get_node_name(prev_p),
                        self.get_node_name(next_p)
                    );
                }
            }
            if prev_p == next_p {
                for (cond, eq1, eq2) in [
                    (prev_a == next_a, prev_b, next_b),
                    (prev_b == next_b, prev_a, next_a),
                    (prev_b == next_a, prev_a, next_b),
                    (prev_a == next_b, prev_b, next_a),
                ] {
                    if cond {
                        let inc = self.add_equal(eq1, eq2);
                        added += inc;
                        if inc > 0 {
                            println!(
                                "{} is between ({},{}) and ({}, {}) => {} == {}",
                                self.get_node_name(prev_p),
                                self.get_node_name(prev_a),
                                self.get_node_name(prev_b),
                                self.get_node_name(next_a),
                                self.get_node_name(next_b),
                                self.get_node_name(eq1),
                                self.get_node_name(eq2),
                            );
                        }
                    }
                }
            }
        }

        let arrows = self
            .graph
            .node_indices()
            .flat_map(|node_index| {
                self.graph
                    .edges_directed(node_index, petgraph::Direction::Outgoing)
                    .map(move |e| (node_index, e.target(), *e.weight()))
            })
            .collect_vec();

        for (a, from, distance) in &arrows {
            added += self.add_from(*from, *a, -distance) as usize;
        }

        added
    }

    fn add_equal(&mut self, first: NodeIndex, second: NodeIndex) -> usize {
        let mut added = 0;
        added += self.add_from(first, second, IVec2::ZERO) as usize;
        added += self.add_from(second, first, IVec2::ZERO) as usize;
        added
    }

    fn add_from(&mut self, node_index: NodeIndex, from: NodeIndex, distance: IVec2) -> bool {
        if let Some(edge) = self.graph.find_edge(node_index, from) {
            let old_distance = self.graph.edge_weight(edge).copied().unwrap();
            if old_distance == distance {
                return false;
            }
            unreachable!()
        }
        self.graph.add_edge(node_index, from, distance);
        true
    }

    fn add_between(&mut self, node_index: NodeIndex, a: NodeIndex, b: NodeIndex) -> bool {
        let new_in_between = Restriction::InBetween {
            middle: node_index,
            a,
            b,
        };
        if self.restrictions.contains(&new_in_between) {
            return false;
        }
        self.restrictions.push(new_in_between);
        true
    }

    fn render_into(&mut self, svg_path: &std::path::Path) -> std::fmt::Result {
        use std::fmt::Write;

        let mut svg = String::new();

        let positions = self
            .graph
            .node_indices()
            .filter_map(|node_index| self.get_position(node_index).map(|pos| (node_index, pos)))
            .collect_vec();

        let mut max_pos = IVec2::splat(i32::MAX);
        let mut min_pos = IVec2::splat(i32::MIN);
        for (_, p) in &positions {
            max_pos = max_pos.max(*p);
            min_pos = min_pos.min(*p);
        }

        let svg_size = Vec2::new(1600f32, 500f32);

        write!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}" height="{}" viewBox="{} {} {} {}">"#,
            svg_size.x, svg_size.y, min_pos.x, min_pos.y, max_pos.x, max_pos.y,
        )?;

        if let Some(pos) = self.get_position(self.get_node_index_by_name("X").unwrap()) {
            write!(
                svg,
                r#"<text x="{}" y="{}" font-size="1000">{}, {}</text>"#,
                pos.x, pos.y, pos.x, pos.y
            )?;
        }

        for (node_index, pos) in &positions {
            writeln!(
                svg,
                r#"<g transform="translate({}, {})" id="{}">"#,
                pos.x,
                pos.y,
                self.get_node_name(*node_index)
            )?;
            writeln!(
                svg,
                "<title>{} ({}, {})</title>",
                self.get_node_name(*node_index),
                pos.x,
                pos.y
            )?;
            writeln!(svg, r#"<circle fill="black" r="100" />"#)?;
            writeln!(svg, r#"</g>"#)?;
        }

        write!(svg, "</svg>")?;

        std::fs::write(svg_path, svg).unwrap();

        Ok(())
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
    let mut restrictions = Vec::new();

    macro_rules! get_node_id {
        ($id:expr) => {
            match node_id_by_name.get($id) {
                Some(node_id) => *node_id,
                None => {
                    let node_id = graph.add_node(Node {
                        name: $id,
                        position: None,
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
                graph.node_weight_mut(node_id).unwrap().position = Some(ivec2);
            }
            PositionDefinition::Between(a, b) => {
                let a_id = get_node_id!(a);
                let b_id = get_node_id!(b);
                let new_resriction = Restriction::InBetween {
                    middle: node_id,
                    a: a_id,
                    b: b_id,
                };
                if !restrictions.contains(&new_resriction) {
                    restrictions.push(new_resriction);
                }
            }
            PositionDefinition::Distance(a, distance) => {
                let a_id = get_node_id!(a);

                let new_resriction = Restriction::Difference {
                    a: node_id,
                    a_minus_b: distance,
                    b: a_id,
                };
                if !restrictions.contains(&new_resriction) {
                    restrictions.push(new_resriction);
                }
            }
        }
    }

    Ok(CoordGraph {
        graph,
        node_id_by_name,
        restrictions,
        calculating: Default::default(),
    })
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    let position = graph.get_position_by_name("SHOVEL").unwrap();
    format!("{},{}", position.x, position.y)
}
#[derive(Debug, Clone, Copy, Eq)]
enum Restriction {
    Difference {
        a: NodeIndex,
        b: NodeIndex,
        a_minus_b: IVec2,
    },
    InBetween {
        middle: NodeIndex,
        a: NodeIndex,
        b: NodeIndex,
    },
}

impl std::cmp::PartialEq for Restriction {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Difference {
                    a: l_a,
                    b: l_b,
                    a_minus_b: l_a_minus_b,
                },
                Self::Difference {
                    a: r_a,
                    b: r_b,
                    a_minus_b: r_a_minus_b,
                },
            ) => {
                (l_a == r_a && l_b == r_b && l_a_minus_b == r_a_minus_b)
                    || (l_a == r_b && l_b == r_a && *l_a_minus_b == -r_a_minus_b)
            }
            (
                Self::InBetween {
                    middle: l_middle,
                    a: l_a,
                    b: l_b,
                },
                Self::InBetween {
                    middle: r_middle,
                    a: r_a,
                    b: r_b,
                },
            ) => l_middle == r_middle && (l_a == r_a && l_b == r_b || l_a == r_b && l_b == r_a),
            _ => false,
        }
    }
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();

    "".to_string()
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
    // #[case::example(EXAMPLE, "0")]
    #[case::actual(ACTUAL, "")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
