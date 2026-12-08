use advent_utils::glam::IVec2;
use advent_utils::math::Rat;
use std::collections::HashMap;

use advent_utils::{rat, winnow};
use itertools::Itertools;
use petgraph::graph::NodeIndex;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    solve(file_content, "SHOVEL")
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    solve(file_content, "X")
}

fn solve(file_content: &str, name: &str) -> String {
    let graph = parse_graph(file_content).unwrap();

    use z3::Solver;

    let solver = Solver::new();

    for n in graph.graph.node_indices() {
        if let Some(p) = graph.get_position(n) {
            let p_vars = graph.get_node_vars(n);
            let pos_x = z3::ast::Real::from_rational(p[0].top as i64, p[0].bottom as i64);
            let pos_y = z3::ast::Real::from_rational(p[1].top as i64, p[1].bottom as i64);

            solver.assert(p_vars[0].eq(&pos_x));
            solver.assert(p_vars[1].eq(&pos_y));
        }
    }

    let zero = z3::ast::Real::from_rational(0, 1);
    for e in &graph.equations {
        let free = e.free;
        match e.coefficients.as_slice() {
            [(pa, a), (pb, b)] => {
                let pa_vars = graph.get_node_vars(*pa);
                let pb_vars = graph.get_node_vars(*pb);
                let a = z3::ast::Real::from_rational(a.top as i64, a.bottom as i64);
                let b = z3::ast::Real::from_rational(b.top as i64, b.bottom as i64);
                let f_x = z3::ast::Real::from_rational(free[0].top as i64, free[0].bottom as i64);
                let f_y = z3::ast::Real::from_rational(free[1].top as i64, free[1].bottom as i64);
                solver.assert((&pa_vars[0] * &a + &pb_vars[0] * &b + &f_x).eq(&zero));
                solver.assert((&pa_vars[1] * &a + &pb_vars[1] * &b + &f_y).eq(&zero));
            }
            [(pa, a), (pb, b), (pc, c)] => {
                let pa_vars = graph.get_node_vars(*pa);
                let pb_vars = graph.get_node_vars(*pb);
                let pc_vars = graph.get_node_vars(*pc);
                let a = z3::ast::Real::from_rational(a.top as i64, a.bottom as i64);
                let b = z3::ast::Real::from_rational(b.top as i64, b.bottom as i64);
                let c = z3::ast::Real::from_rational(c.top as i64, c.bottom as i64);
                let f_x = z3::ast::Real::from_rational(free[0].top as i64, free[0].bottom as i64);
                let f_y = z3::ast::Real::from_rational(free[1].top as i64, free[1].bottom as i64);
                solver.assert(
                    (&pa_vars[0] * &a + &pb_vars[0] * &b + &pc_vars[0] * &c + &f_x).eq(&zero),
                );
                solver.assert(
                    (&pa_vars[1] * &a + &pb_vars[1] * &b + &pc_vars[1] * &c + &f_y).eq(&zero),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    let int_solution = graph
        .get_node_vars_by_name(name)
        .iter()
        .map(|x| x.to_int())
        .collect_vec();

    if let Some(solution) = solver.solutions(int_solution, false).next() {
        return format!("{},{}", solution[0], solution[1]);
    }

    "".to_owned()
}

struct Node<'t> {
    names: Vec<&'t str>,
    position: Option<[Rat; 2]>,
    position_vars: [z3::ast::Real; 2],
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.names.first().unwrap())?;
        if let Some(p) = self.position {
            write!(f, "at {:?},{:?}", p[0], p[1])?;
        }

        Ok(())
    }
}

type InnerGraph<'t> = petgraph::graph::DiGraph<Node<'t>, IVec2>;

struct CoordGraph<'t> {
    graph: InnerGraph<'t>,
    node_id_by_name: HashMap<&'t str, NodeIndex>,
    equations: Vec<Equation>,
}

impl<'t> CoordGraph<'t> {
    fn get_node_vars_by_name(&self, name: &str) -> &[z3::ast::Real; 2] {
        let id = self.get_node_index_by_name(name).unwrap();

        self.get_node_vars(id)
    }
    fn get_node_vars(&self, node_index: NodeIndex) -> &[z3::ast::Real; 2] {
        &self.graph.node_weight(node_index).unwrap().position_vars
    }

    fn get_position(&self, node_index: NodeIndex) -> Option<[Rat; 2]> {
        if let Some(p) = self.graph.node_weight(node_index).and_then(|x| x.position) {
            return Some(p);
        }
        None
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

    let parse_at = winnow::combinator::preceded(
        "at ",
        winnow::combinator::separated_pair(dec_int, ',', dec_int)
            .map(|(x, y)| PositionDefinition::At(IVec2::new(x, y))),
    );
    let parse_between = winnow::combinator::preceded(
        "between ",
        winnow::combinator::separated_pair(parse_id, " and ", parse_id)
            .map(|(x, y)| PositionDefinition::Between(x, y)),
    );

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
                        position_vars: [
                            z3::ast::Real::fresh_const(format!("{}_x", $id).as_str()),
                            z3::ast::Real::fresh_const(format!("{}_y", $id).as_str()),
                        ],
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
                graph.node_weight_mut(node_id).unwrap().position =
                    Some([rat!(ivec2.x), rat!(ivec2.y)]);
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
    })
}

#[derive(Debug, Clone, Eq)]
struct Equation {
    free: [Rat; 2],
    coefficients: Vec<(NodeIndex, Rat)>,
}

impl std::cmp::Ord for Equation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let first_coef_signum = rat!(self.coefficients.first().unwrap().1.signum());
        let other_first_coef_signum = rat!(other.coefficients.first().unwrap().1.signum());
        for (a, b) in self
            .coefficients
            .iter()
            .copied()
            .zip(other.coefficients.iter().copied())
        {
            if a.0 != b.0 {
                return a.0.cmp(&b.0);
            }
            if a.1 * first_coef_signum != b.1 * other_first_coef_signum {
                return a.1.cmp(&b.1);
            }
        }

        self.coefficients
            .len()
            .cmp(&other.coefficients.len())
            .then_with(|| self.free.cmp(&other.free))
    }
}
impl std::cmp::PartialOrd for Equation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Equation {
    fn middle(middle: NodeIndex, a: NodeIndex, b: NodeIndex) -> Self {
        Self::new(
            [Rat::ZERO; 2],
            vec![(a, rat!(1, 2u128)), (b, rat!(1, 2u128)), (middle, rat!(-1))],
        )
        .unwrap()
    }

    fn distance(a: NodeIndex, b: NodeIndex, a_minus_b: IVec2) -> Self {
        Self::new(
            [rat!(-a_minus_b.x), rat!(-a_minus_b.y)],
            vec![(a, rat!(1)), (b, rat!(-1))],
        )
        .unwrap()
    }

    fn new(free: [Rat; 2], coefficients: Vec<(NodeIndex, Rat)>) -> Option<Self> {
        let res = Self { free, coefficients };
        res.normalize()
    }

    fn normalize(mut self) -> Option<Self> {
        let coefficients = &mut self.coefficients;

        coefficients.sort_unstable_by_key(|x| x.0);
        let mut ptr = 0;
        while ptr < coefficients.len() - 1 {
            if coefficients[ptr].0 == coefficients[ptr + 1].0 {
                let next_coef = coefficients[ptr + 1].1;
                coefficients[ptr].1 += next_coef;
                coefficients.remove(ptr + 1);
                continue;
            }
            ptr += 1;
        }
        coefficients.retain(|x| x.1 != rat!(0));

        if coefficients.is_empty() {
            assert!(self.free == [Rat::ZERO; 2]);
            return None;
        }

        let mut min_coef = coefficients
            .iter()
            .map(|x| if x.1 < rat!(0) { x.1 * rat!(-1) } else { x.1 })
            .min()
            .unwrap();

        if coefficients.first().map(|x| x.1).unwrap() < rat!(0) {
            min_coef *= rat!(-1);
        }

        if min_coef == rat!(0) {
            dbg!(min_coef, coefficients, self.free);
            unreachable!();
        }

        assert!(coefficients.iter().all(|x| x.1 != rat!(0)));

        if min_coef != rat!(1) {
            for (_, c) in coefficients {
                *c /= min_coef;
            }
            self.free = self.free.map(|x| x / min_coef);
        }

        Some(self)
    }
}

impl std::cmp::PartialEq for Equation {
    fn eq(&self, other: &Self) -> bool {
        let first_coef = rat!(self.coefficients[0].1.signum());
        let other_first_coef = rat!(other.coefficients[0].1.signum());
        self.free == other.free
            && self.coefficients.len() == other.coefficients.len()
            && self
                .coefficients
                .iter()
                .copied()
                .zip(other.coefficients.iter().copied())
                .all(|(a, b)| a.0 == b.0 && a.1 * first_coef == b.1 * other_first_coef)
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
