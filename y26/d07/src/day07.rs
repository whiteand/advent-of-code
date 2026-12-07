use advent_utils::glam::IVec2;
use advent_utils::math::Rat;
use petgraph::dot::{Config, Dot};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use advent_utils::{rat, winnow};
use itertools::Itertools;
use petgraph::graph::NodeIndex;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    let position = graph.calculate_position_by_name("SHOVEL").unwrap();
    format!("{},{}", position.x, position.y)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();

    while graph.infer_relations() > 0 {}

    graph.print_all_equations();

    let dot_path = std::path::PathBuf::from_str("graph.dot").unwrap();
    graph.save_as_dot(dot_path.as_path());

    let position = graph.get_position(graph.get_node_index_by_name("X").unwrap());

    // graph.render_into(path.as_path()).unwrap();
    if let Some(position) = position {
        format!("{},{}", position.x, position.y)
    } else {
        "".to_owned()
    }
}

struct Node<'t> {
    names: Vec<&'t str>,
    position: Option<IVec2>,
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.names.first().unwrap())?;
        if let Some(p) = self.position {
            write!(f, "at {},{}", p.x, p.y)?;
        }

        Ok(())
    }
}

type InnerGraph<'t> = petgraph::graph::DiGraph<Node<'t>, IVec2>;

struct CoordGraph<'t> {
    graph: InnerGraph<'t>,
    node_id_by_name: HashMap<&'t str, NodeIndex>,
    equations: Vec<Equation>,
    calculating: HashSet<NodeIndex>,
}

impl<'t> CoordGraph<'t> {
    fn calculate_position_by_name(&mut self, name: &str) -> Option<IVec2> {
        let node_id = self.get_node_index_by_name(name)?;

        self.calculate_position(node_id)
    }

    fn calculate_position(&mut self, node_index: NodeIndex) -> Option<IVec2> {
        assert!(self.calculating.is_empty());
        Self::inner_calculate_position(
            &mut self.graph,
            &self.equations,
            &mut self.calculating,
            node_index,
        )
    }

    fn get_node_name(&self, index: NodeIndex) -> &str {
        self.graph
            .node_weight(index)
            .unwrap()
            .names
            .first()
            .unwrap()
    }

    fn print_all_equations(&self) {
        for (i, eq) in self.equations.iter().enumerate() {
            print!("[{i:3}] ");
            eq.print(&self.graph);
            println!();
        }
    }

    fn inner_calculate_position(
        graph: &mut InnerGraph<'_>,
        equations: &[Equation],
        calculating: &mut HashSet<NodeIndex>,
        node_index: NodeIndex,
    ) -> Option<IVec2> {
        if let Some(p) = graph.node_weight(node_index).unwrap().position {
            return Some(p);
        }
        if calculating.contains(&node_index) {
            return None;
        }
        calculating.insert(node_index);

        // println!("Searching for {}", self.get_node_name(node_index));

        macro_rules! find_pos {
            ($a:expr) => {{
                let ind = $a;
                if calculating.contains(&ind) {
                    None
                } else {
                    let res = Self::inner_calculate_position(graph, equations, calculating, ind);
                    // println!("Found for {}", self.get_node_name(ind));
                    res
                }
            }};
        }

        'eq: for equation in equations {
            if !equation.related_nodes().contains(&node_index) {
                continue;
            }

            let mut others = HashMap::<NodeIndex, (Rat, IVec2)>::new();
            let mut my_coef = rat!(0);
            for (other_node_index, coef) in &equation.coefficients {
                if *other_node_index == node_index {
                    my_coef = *coef;
                    continue;
                }
                let Some(res) = find_pos!(*other_node_index) else {
                    continue 'eq;
                };
                others.insert(*other_node_index, (*coef, res));
            }
            assert_ne!(my_coef, rat!(0));
            let mut pos = [Rat::ZERO; 2];

            for (_, (coef, res)) in others {
                pos[0] -= coef * rat!(res.x);
                pos[1] -= coef * rat!(res.y);
            }
            pos = [0, 1].map(|p| (pos[p] - equation.free[p]) / my_coef);

            let pos = IVec2::new(pos[0].try_into().unwrap(), pos[1].try_into().unwrap());
            graph.node_weight_mut(node_index).unwrap().position = Some(pos);
            calculating.remove(&node_index);
            return Some(pos);
        }

        calculating.remove(&node_index);

        None
    }
    fn get_position(&self, node_index: NodeIndex) -> Option<IVec2> {
        if let Some(p) = self.graph.node_weight(node_index).and_then(|x| x.position) {
            return Some(p);
        }
        None
    }

    fn get_node_index_by_name(&self, name: &str) -> Option<NodeIndex> {
        self.node_id_by_name.get(name).copied()
    }

    // fn failed_to_find_pos(&self, a: NodeIndex) {
    //     let name = self.graph.node_weight(a).unwrap().name;
    //     println!("Failed to find position of \"{name}\"");
    // }

    // fn render_into(&mut self, svg_path: &std::path::Path) -> std::fmt::Result {
    //     use std::fmt::Write;

    //     let mut svg = String::new();

    //     let positions = self
    //         .graph
    //         .node_indices()
    //         .filter_map(|node_index| {
    //             self.calculate_position(node_index)
    //                 .map(|pos| (node_index, pos))
    //         })
    //         .collect_vec();

    //     let mut max_pos = IVec2::splat(i32::MIN);
    //     let mut min_pos = IVec2::splat(i32::MAX);
    //     for (_, p) in &positions {
    //         max_pos = max_pos.max(*p);
    //         min_pos = min_pos.min(*p);
    //     }

    //     let svg_size = Vec2::new(1600f32, 500f32);

    //     write!(
    //         svg,
    //         r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{}" height="{}" viewBox="{} {} {} {}">"#,
    //         svg_size.x,
    //         svg_size.y,
    //         min_pos.x - 20,
    //         min_pos.y - 20,
    //         max_pos.x + 20,
    //         max_pos.y + 20,
    //     )?;

    //     if let Some(pos) = self.calculate_position(self.get_node_index_by_name("X").unwrap()) {
    //         write!(
    //             svg,
    //             r#"<text x="{}" y="{}" font-size="1000">{}, {}</text>"#,
    //             pos.x, pos.y, pos.x, pos.y
    //         )?;
    //     }

    //     for (node_index, pos) in &positions {
    //         writeln!(
    //             svg,
    //             r#"<g transform="translate({}, {})" id="{}">"#,
    //             pos.x,
    //             pos.y,
    //             self.get_node_name(*node_index)
    //         )?;
    //         writeln!(
    //             svg,
    //             "<title>{} ({}, {})</title>",
    //             self.get_node_name(*node_index),
    //             pos.x,
    //             pos.y
    //         )?;
    //         writeln!(svg, r#"<circle fill="black" r="20" />"#)?;
    //         writeln!(svg, r#"</g>"#)?;
    //     }

    //     let mut i = 0;
    //     macro_rules! print_svg {
    //         ($($arg:tt)*) => {{
    //             writeln!(
    //                 svg,
    //                 r#"<text x="{}" y="{}" font-size="100">{}</text>"#,
    //                 min_pos.x + 100,
    //                 min_pos.y + i * 100 + 100,
    //                 format!($($arg)*),
    //             )?;
    //             i += 1;
    //         }};
    //     }
    //     for n in self.graph.node_indices() {
    //         if self.calculate_position(n).is_some() {
    //             continue;
    //         }
    //         print_svg!("{}", self.get_node_name(n));
    //         i += 1;
    //     }

    //     write!(svg, "</svg>")?;

    //     std::fs::write(svg_path, svg).unwrap();

    //     Ok(())
    // }

    fn save_as_dot(&mut self, dot_path: &std::path::Path) {
        let mut saved_graph = petgraph::graph::DiGraph::<String, String>::new();

        for n in self.graph.node_indices() {
            self.calculate_position(n);
        }

        let unknown_cnt = self
            .graph
            .node_indices()
            .filter(|x| self.get_position(*x).is_none())
            .count();
        println!("Unknown {unknown_cnt}");

        for n in self.graph.node_indices() {
            saved_graph.add_node(format!("{}", self.get_node_name(n)));
        }
        for r in self.equations.iter() {
            let has_unknown_position = r.related_nodes().any(|n| self.get_position(n).is_none());
            if !has_unknown_position {
                continue;
            }
            let between_node = saved_graph.add_node(format!("+{:?},{:?}=0", r.free[0], r.free[1]));

            for (n, coef) in &r.coefficients {
                saved_graph.add_edge(between_node, *n, format!("{:?}", coef));
            }
        }
        let get_node_attrs = |_, (b, label): (NodeIndex, &String)| {
            if label.starts_with("+") {
                format!(
                    r##"style="filled"; fillcolor="#eaeaea"; fontcolor="#fff" label="{label}""##
                )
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

    fn infer_between_relations(&mut self) -> usize {
        // let betweens = self
        //     .equations
        //     .iter()
        //     .filter_map(|x| match x {
        //         Equation::Linear2 {
        //             c: a_ka_plus_b_kb,
        //             a,
        //             b,
        //             ka,
        //             kb,
        //         } => Some((*a_ka_plus_b_kb, *a, *b, *ka, *kb)),
        //         _ => None,
        //     })
        //     .collect_vec();

        // for [(ps, pa, pb, pka, pkb), (ns, na, nb, nka, nkb)] in
        //     betweens.iter().copied().array_combinations::<2>()
        // {
        //     if ps == ns && pa == na && pb == nb && pka == nka && pkb == nkb {
        //         added += self.add_equal(ps, ns);
        //         continue;
        //     }
        //     if ps == ns && pa == nb && pb == na && pka == nkb && pkb == nka {
        //         added += self.add_equal(ps, ns);
        //         continue;
        //     }
        //     assert_ne!(ps, pa);
        //     assert_ne!(ps, pb);
        //     assert_ne!(pa, pb);
        //     assert_ne!(ns, na);
        //     assert_ne!(ns, nb);
        //     assert_ne!(na, nb);
        // }

        0
    }

    fn infer_distance_relations(&mut self) -> usize {
        // let distances = self
        //     .equations
        //     .iter()
        //     .filter_map(|x| match x {
        //         Equation::Difference { a, b, a_minus_b } => Some((a, b, a_minus_b)),
        //         _ => None,
        //     })
        //     .collect_vec();

        // for [(pa, pb, pa_minus_b), (na, nb, na_minus_b)] in
        //     distances.iter().copied().array_combinations()
        // {
        //     if pa == na {
        //         added += self.add_symmetric_from(nb, pb, pa_minus_b - na_minus_b);
        //     }
        //     if pa == nb {
        //         added += self.add_symmetric_from(na, pb, pa_minus_b + na_minus_b);
        //     }
        //     if pb == na {
        //         added += self.add_symmetric_from(pa, nb, na_minus_b + pa_minus_b);
        //     }
        //     if pb == nb {
        //         added += self.add_symmetric_from(pa, na, pa_minus_b - na_minus_b);
        //     }
        // }

        // for (a, b, a_minus_b) in &distances {
        //     added += self.add_from(*b, *a, -a_minus_b) as usize;
        // }
        0
    }
    fn infer_relations(&mut self) -> usize {
        self.infer_between_relations() + self.infer_distance_relations()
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
    let mut equations = Vec::new();

    macro_rules! get_node_id {
        ($id:expr) => {
            match node_id_by_name.get($id) {
                Some(node_id) => *node_id,
                None => {
                    let node_id = graph.add_node(Node {
                        names: vec![$id],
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
                let new_equation = Equation::middle(node_id, a_id, b_id);
                if !equations.contains(&new_equation) {
                    equations.push(new_equation);
                }
            }
            PositionDefinition::Distance(a, distance) => {
                let a_id = get_node_id!(a);

                let new_equation = Equation::distance(node_id, a_id, distance);

                if !equations.contains(&new_equation) {
                    equations.push(new_equation);
                }
            }
        }
    }

    Ok(CoordGraph {
        graph,
        node_id_by_name,
        equations,
        calculating: Default::default(),
    })
}

#[derive(Debug, Clone, Eq)]
struct Equation {
    free: [Rat; 2],
    coefficients: Vec<(NodeIndex, Rat)>,
}

impl Equation {
    fn print(&self, graph: &InnerGraph) {
        print!("0 = ");
        if self.free != [rat!(0); 2] {
            print!("{:?},{:?}", self.free[0], self.free[1]);
        }
        for (i, (n, c)) in self.coefficients.iter().copied().enumerate() {
            if self.free != [rat!(0); 2] || i > 0 {
                if c > rat!(0) {
                    print!(" + ");
                } else {
                    print!(" - ");
                }
            }
            let pos_c = if c > rat!(0) { c } else { c * rat!(-1) };
            if pos_c == rat!(1) {
                print!("{}", graph.node_weight(n).unwrap().names.first().unwrap());
            } else {
                print!(
                    "{:?} * {}",
                    pos_c,
                    graph.node_weight(n).unwrap().names.first().unwrap()
                );
            }
        }
    }

    fn middle(middle: NodeIndex, a: NodeIndex, b: NodeIndex) -> Self {
        Self::new(
            [Rat::ZERO; 2],
            vec![(a, rat!(1, 2u128)), (b, rat!(1, 2u128)), (middle, rat!(-1))],
        )
    }

    fn distance(a: NodeIndex, b: NodeIndex, a_minus_b: IVec2) -> Self {
        // a - a_minus_b - b = 0
        Self::new(
            [rat!(-a_minus_b.x), rat!(-a_minus_b.y)],
            vec![(a, rat!(1)), (b, rat!(-1))],
        )
    }
    fn new(free: [Rat; 2], coefficients: Vec<(NodeIndex, Rat)>) -> Self {
        let mut res = Self { free, coefficients };
        res.normalize();
        res
    }

    fn normalize(&mut self) {
        let coefficients = &mut self.coefficients;
        coefficients.sort_unstable_by_key(|x| x.0);
        let mut ptr = 0;
        while ptr < coefficients.len() - 1 {
            if coefficients[ptr].1 == rat!(0) {
                coefficients.remove(ptr);
                continue;
            }
            if coefficients[ptr].0 == coefficients[ptr + 1].0 {
                let next_coef = coefficients[ptr + 1].1;
                coefficients[ptr].1 += next_coef;
                coefficients.remove(ptr + 1);
                continue;
            }
            ptr += 1;
        }

        assert!(!coefficients.is_empty());

        let min_coef = coefficients
            .iter()
            .map(|x| if x.1 < rat!(0) { x.1 * rat!(-1) } else { x.1 })
            .min()
            .unwrap();

        if min_coef != rat!(1) {
            for (_, c) in coefficients {
                *c /= min_coef;
            }
            self.free = self.free.map(|x| x / min_coef);
        }
    }
}

impl Equation {
    fn related_nodes(&self) -> impl Iterator<Item = NodeIndex> {
        self.coefficients.iter().map(|x| x.0)
    }
}

impl std::cmp::PartialEq for Equation {
    fn eq(&self, other: &Self) -> bool {
        self.free == other.free
            && self.coefficients.len() == other.coefficients.len()
            && self
                .coefficients
                .iter()
                .copied()
                .zip(other.coefficients.iter().copied())
                .all(|(a, b)| a == b)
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
