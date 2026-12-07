use advent_utils::glam::{IVec2, Vec2};
use petgraph::Graph;
use petgraph::dot::{Config, Dot};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use advent_utils::winnow;
use itertools::{Either, Itertools};
use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    let position = graph
        .calculate_position(graph.get_node_index_by_name("SHOVEL").unwrap())
        .unwrap();
    format!("{},{}", position.x, position.y)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();

    graph.infer_relations();
    for n in graph.graph.node_indices() {
        graph.calculate_position(n);
    }

    let position = graph.get_position(graph.get_node_index_by_name("X").unwrap());
    let path = std::path::PathBuf::from_str("graph.svg").unwrap();
    let dot_path = std::path::PathBuf::from_str("graph.dot").unwrap();
    // graph.render_into(path.as_path()).unwrap();
    graph.save_as_dot(dot_path.as_path());
    if let Some(position) = position {
        format!("{},{}", position.x, position.y)
    } else {
        "".to_owned()
    }
}

struct Node<'t> {
    name: &'t str,
    position: Option<IVec2>,
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(p) = self.position {
            write!(f, "at {},{}", p.x, p.y)?;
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
    fn calculate_position_by_name(&mut self, name: &str) -> Option<IVec2> {
        let node_id = self.get_node_index_by_name(name)?;
        self.calculate_position(node_id)
    }

    fn get_node_name(&self, index: NodeIndex) -> &str {
        self.graph.node_weight(index).unwrap().name
    }

    fn calculate_position(&mut self, node_index: NodeIndex) -> Option<IVec2> {
        // println!("Searching for {}", self.get_node_name(node_index));

        if let Some(p) = self.get_position(node_index) {
            return Some(p);
        }

        macro_rules! find_pos {
            ($a:expr) => {{
                let ind = $a;
                if self.calculating.contains(&ind) {
                    None
                } else {
                    self.calculating.insert(ind);
                    let res = self.calculate_position(ind);
                    self.calculating.remove(&ind);
                    res
                }
            }};
        }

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
                        let Some(middle_pos) = find_pos!(middle) else {
                            continue;
                        };
                        let Some(b_pos) = find_pos!(b) else {
                            continue;
                        };

                        // middle_pos * 2 -  b_pos = a_pos
                        let pos = middle_pos * 2 - b_pos;
                        self.set_pos(node_index, pos);
                        return Some(pos);
                    }
                    if b == node_index {
                        let Some(middle_pos) = find_pos!(middle) else {
                            continue;
                        };
                        let Some(a_pos) = find_pos!(a) else {
                            continue;
                        };

                        let pos = middle_pos * 2 - a_pos;
                        self.set_pos(node_index, pos);
                        return Some(pos);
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
    fn get_position(&self, node_index: NodeIndex) -> Option<IVec2> {
        if let Some(p) = self.graph.node_weight(node_index).and_then(|x| x.position) {
            return Some(p);
        }
        None
    }

    fn get_restrictions(&self, node_index: NodeIndex) -> impl Iterator<Item = Restriction> {
        self.restrictions
            .iter()
            .copied()
            .filter(move |x| x.related_nodes().contains(&node_index))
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

    fn render_into(&mut self, svg_path: &std::path::Path) -> std::fmt::Result {
        use std::fmt::Write;

        let mut svg = String::new();

        let positions = self
            .graph
            .node_indices()
            .filter_map(|node_index| {
                self.calculate_position(node_index)
                    .map(|pos| (node_index, pos))
            })
            .collect_vec();

        let mut max_pos = IVec2::splat(i32::MIN);
        let mut min_pos = IVec2::splat(i32::MAX);
        for (_, p) in &positions {
            max_pos = max_pos.max(*p);
            min_pos = min_pos.min(*p);
        }

        let svg_size = Vec2::new(1600f32, 500f32);

        write!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}" height="{}" viewBox="{} {} {} {}">"#,
            svg_size.x,
            svg_size.y,
            min_pos.x - 20,
            min_pos.y - 20,
            max_pos.x + 20,
            max_pos.y + 20,
        )?;

        if let Some(pos) = self.calculate_position(self.get_node_index_by_name("X").unwrap()) {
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
            writeln!(svg, r#"<circle fill="black" r="20" />"#)?;
            writeln!(svg, r#"</g>"#)?;
        }

        let mut i = 0;
        macro_rules! print_svg {
            ($($arg:tt)*) => {{
                writeln!(
                    svg,
                    r#"<text x="{}" y="{}" font-size="100">{}</text>"#,
                    min_pos.x + 100,
                    min_pos.y + i * 100 + 100,
                    format!($($arg)*),
                )?;
                i += 1;
            }};
        }
        for n in self.graph.node_indices() {
            if self.calculate_position(n).is_some() {
                continue;
            }
            print_svg!("{}", self.get_node_name(n));
            i += 1;
        }

        write!(svg, "</svg>")?;

        std::fs::write(svg_path, svg).unwrap();

        Ok(())
    }

    fn save_as_dot(&mut self, dot_path: &std::path::Path) {
        let mut saved_graph = petgraph::graph::DiGraph::<String, String>::new();

        for n in self.graph.node_indices() {
            self.calculate_position(n);
        }
        for n in self.graph.node_indices() {
            saved_graph.add_node(format!("{}", self.get_node_name(n)));
        }
        for r in self.restrictions.iter().copied().collect_vec() {
            let has_unknown_position = r.related_nodes().any(|n| self.get_position(n).is_none());
            if !has_unknown_position {
                continue;
            }
            match r {
                Restriction::Difference { a, b, a_minus_b } => {
                    saved_graph.add_edge(a, b, format!("{},{}", a_minus_b.x, a_minus_b.y));
                }
                Restriction::InBetween { middle, a, b } => {
                    let between_node = saved_graph.add_node(format!("between"));
                    saved_graph.add_edge(middle, between_node, format!(""));
                    saved_graph.add_edge(between_node, a, format!(""));
                    saved_graph.add_edge(between_node, b, format!(""));
                }
            }
        }
        let get_node_attrs = |_, (b, label)| {
            if label == "between" {
                format!(r##"style="filled"; fillcolor="#eaeaea"; fontcolor="#fff" label="<->""##)
            } else if let Some(_) = self.get_position(b) {
                format!(
                    r##"label="{}"; style="filled"; fillcolor="#1e1e1e"; fontcolor="#ffffff" "##,
                    label
                )
            } else {
                format!(r#"label="{}""#, label)
            }
        };

        let dot = Dot::with_attr_getters(
            &saved_graph,
            &[Config::NodeNoLabel],
            &|_, _| String::new(),
            &get_node_attrs,
        );
        std::fs::write(dot_path, format!("{dot}")).unwrap()
    }

    fn infer_relations(&mut self) -> usize {
        let mut added = 0;

        let betweens = self
            .restrictions
            .iter()
            .filter_map(|x| match x {
                Restriction::InBetween { middle, a, b } => Some((*middle, *a, *b)),
                _ => None,
            })
            .collect_vec();

        for [r1, r2] in betweens.iter().copied().array_combinations::<2>() {
            match (r1, r2) {
                ((prev_p, prev_a, prev_b), (next_p, next_a, next_b)) => {
                    if prev_p != next_p && prev_a == next_a && prev_b == next_b {
                        let inc = self.add_equal(prev_p, next_p);
                        added += inc;
                        if inc > 0 {
                            // println!(
                            //     "{} and {} are both between {} and {} => {} = {}",
                            //     self.get_node_name(prev_p),
                            //     self.get_node_name(next_p),
                            //     self.get_node_name(next_a),
                            //     self.get_node_name(next_b),
                            //     self.get_node_name(prev_p),
                            //     self.get_node_name(next_p)
                            // );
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
                                    // println!(
                                    //     "{} is between ({},{}) and ({}, {}) => {} == {}",
                                    //     self.get_node_name(prev_p),
                                    //     self.get_node_name(prev_a),
                                    //     self.get_node_name(prev_b),
                                    //     self.get_node_name(next_a),
                                    //     self.get_node_name(next_b),
                                    //     self.get_node_name(eq1),
                                    //     self.get_node_name(eq2),
                                    // );
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let distances = self
            .restrictions
            .iter()
            .copied()
            .filter_map(|x| match x {
                Restriction::Difference { a, b, a_minus_b } => Some((a, b, a_minus_b)),
                _ => None,
            })
            .collect_vec();

        for (a, b, a_minus_b) in &distances {
            added += self.add_from(*b, *a, -a_minus_b) as usize;
        }

        added
    }

    fn add_equal(&mut self, a: NodeIndex, b: NodeIndex) -> usize {
        self.add_symmetric_from(a, b, IVec2::ZERO)
    }
    fn add_symmetric_from(&mut self, a: NodeIndex, b: NodeIndex, a_minus_b: IVec2) -> usize {
        let mut added = 0;
        added += self.add_from(a, b, a_minus_b) as usize;
        added += self.add_from(b, a, -a_minus_b) as usize;
        added
    }

    fn add_from(&mut self, a: NodeIndex, b: NodeIndex, a_minus_b: IVec2) -> bool {
        let restriction = Restriction::Difference { a, b, a_minus_b };
        if self.restrictions.contains(&restriction) {
            return false;
        }
        self.restrictions.push(restriction);
        true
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

impl Restriction {
    fn related_nodes(self) -> impl Iterator<Item = NodeIndex> {
        match self {
            Restriction::Difference { a, b, .. } => Either::Right([a, b].into_iter()),
            Restriction::InBetween { middle, a, b } => Either::Left([a, b, middle].into_iter()),
        }
    }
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
