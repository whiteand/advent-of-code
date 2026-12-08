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

    loop {
        let duplicate_pairs = graph.get_duplicate_pair().collect_vec();
        if duplicate_pairs.is_empty() {
            break;
        }
        for (a, b) in duplicate_pairs {
            print!("Rename");
            if let Some(name) = graph.get_node_name(a) {
                print!(" {}", name);
            } else {
                print!(" {:?}", a);
            }
            if let Some(name) = graph.get_node_name(b) {
                print!(" {}", name);
            } else {
                print!(" {:?}", b);
            }
            graph.rename(a, b);
            println!(" equations={}", graph.equations.len());
        }
    }

    let bbc_id = graph.get_node_index_by_name("BBC").unwrap();
    let hpc_id = graph.get_node_index_by_name("HPC").unwrap();
    println!("Equations:");
    for id in [bbc_id, hpc_id] {
        println!("Id={id:?}");
        // SHPDGP + BBC - 2 * GGDTR
        for (i, eq) in graph.iter_equations_by_node_id(id) {
            print!("[{i}]: ");
            eq.print(&graph.graph);
            println!();
        }
    }

    if false {
        graph.print_all_equations();
    }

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
    related_equations: HashMap<NodeIndex, Vec<usize>>,
    calculating: HashSet<NodeIndex>,
}

impl<'t> CoordGraph<'t> {
    fn iter_equations_by_node_id(
        &self,
        node_index: NodeIndex,
    ) -> impl Iterator<Item = (usize, &Equation)> {
        self.related_equations
            .get(&node_index)
            .map(|x| x.as_slice())
            .unwrap_or_default()
            .iter()
            .copied()
            .map(|ind| (ind, &self.equations[ind]))
    }

    fn recalculated_related_equations(&mut self) {
        for (_, v) in &mut self.related_equations {
            v.clear();
        }
        for (ind, eq) in self.equations.iter().enumerate() {
            for n in eq.related_nodes() {
                self.related_equations.entry(n).or_default().push(ind);
            }
        }
    }
    fn calculate_position_by_name(&mut self, name: &str) -> Option<IVec2> {
        let node_id = self.get_node_index_by_name(name)?;

        self.calculate_position(node_id)
    }

    fn get_duplicate_pair(&self) -> impl Iterator<Item = (NodeIndex, NodeIndex)> {
        self.graph
            .node_indices()
            .cartesian_product(self.graph.node_indices())
            .filter(|x| x.0 != x.1 && self.is_duplicate(x.0, x.1))
    }

    fn rename(
        &mut self,
        mut old_node_index: NodeIndex,
        mut new_node_index: NodeIndex,
    ) -> NodeIndex {
        if old_node_index == new_node_index {
            return old_node_index;
        }
        if old_node_index < new_node_index {
            (old_node_index, new_node_index) = (new_node_index, old_node_index)
        }
        for eq in self.equations.iter_mut() {
            eq.rename(old_node_index, new_node_index);
        }

        self.equations.sort();
        self.equations.dedup();

        let old_names =
            std::mem::take(&mut self.graph.node_weight_mut(old_node_index).unwrap().names);

        {
            let names = &mut self.graph.node_weight_mut(new_node_index).unwrap().names;
            for old_name in old_names {
                names.push(old_name);
                self.node_id_by_name.insert(old_name, new_node_index);
            }
            names.sort();
            names.dedup();
        }

        self.recalculated_related_equations();

        new_node_index
    }

    fn get_distance_between(&self, u_id: NodeIndex, v_id: NodeIndex) -> Option<[Rat; 2]> {
        if u_id == v_id {
            return Some([Rat::ZERO; 2]);
        }
        if let Some(u) = self.get_position(u_id)
            && let Some(v) = self.get_position(v_id)
        {
            let x = rat!(v.x - u.x);
            let y = rat!(v.y - u.y);

            return Some([x, y]);
        };

        for (_, eq) in self
            .iter_equations_by_node_id(u_id)
            .filter(|x| x.1.coefficients.len() == 2)
            .chain(
                self.iter_equations_by_node_id(v_id)
                    .filter(|x| x.1.coefficients.len() == 2),
            )
        {
            let Some(a) = eq.get_coefficient(u_id) else {
                continue;
            };
            let Some(b) = eq.get_coefficient(v_id) else {
                continue;
            };
            if b == rat!(0) {
                continue;
            }
            if a.abs() != b.abs() {
                continue;
            }
            if a == b {
                continue;
            }

            return Some(eq.free.map(|f| -f / b));
        }

        None
    }

    fn is_transitive_duplicate(&self, a: NodeIndex, b: NodeIndex) -> bool {
        //         PNKP is between DMGW and NRKRV
        // DMGW is between BST and GVT
        // GG is -147,-118 from WPRDRM
        // KDRDDW is between RJCGDC and GG
        // BFFC is +147,+118 from RJCGDC
        // KH is between WPRDRM and BFFC
        // BFFC is +147,+118 from RJCGDC

        // KH = KDRDDW + (147,118)

        if a == b {
            return false;
        }
        // DMGW = a
        // GG = m
        // RJCGDC = n
        // WPRDRM = k
        // BFFC = t
        // delta = 147,118
        // KH = b
        //

        //

        let [a_eqs, b_eqs] = [a, b].map(|id| {
            self.iter_equations_by_node_id(id)
                .map(|(_, eq)| eq)
                .filter(|eq| eq.coefficients.len() == 3 && eq.free == [Rat::ZERO; 2])
                .collect_vec()
        });

        for a_eq in &a_eqs {
            let a_coef = a_eq.get_coefficient(a).unwrap();
            let (m, m_coef) = a_eq
                .coefficients
                .iter()
                .find(|x| x.0 != a)
                .map(|x| (x.0, x.1))
                .unwrap();
            let (n, n_coef) = a_eq
                .coefficients
                .iter()
                .find(|x| x.0 != a && x.0 != m)
                .map(|x| (x.0, x.1))
                .unwrap();

            //

            // a_coef * a + m_coef * m + n_coef * n = 0
            // a + m_coef / a_coef * m + n_coef / a_coef * n = 0
            // k = m + delta
            // t = n + delta
            // b + k_coef / b_coef * k + t_coef / b_coef * t = 0

            // b + k_coef / b_coef * m  + t_coef / b_coef * n + (k_coef / b_coef + t_coef / b_coef) * delta= 0
            // a + m_coef / a_coef * m + n_coef / a_coef * n = 0
            // (b-a) + (k_coef / b_coef  - m_coef / a_coef ) * m + (t_coef / b_coef  - n_coef / a_coef )* n + (k_coef / b_coef + t_coef / b_coef) * delta
            // b = a | if
            //       | k_coef / b_coef  - m_coef / a_coef = 0
            //       | t_coef / b_coef  - n_coef / a_coef = 0
            //       | k_coef / b_coef + t_coef / b_coef = 0 || delta = 0

            for b_eq in &b_eqs {
                let b_coef = b_eq.get_coefficient(b).unwrap();
                let (k_or_t, k_or_t_coef) = b_eq
                    .coefficients
                    .iter()
                    .find(|x| x.0 != b)
                    .map(|x| (x.0, x.1))
                    .unwrap();
                let (t_or_k, t_or_k_coef) = b_eq
                    .coefficients
                    .iter()
                    .find(|x| x.0 != b && x.0 != k_or_t)
                    .map(|x| (x.0, x.1))
                    .unwrap();

                for (k, k_coef, t, t_coef) in [
                    (k_or_t, k_or_t_coef, t_or_k, t_or_k_coef),
                    (t_or_k, t_or_k_coef, k_or_t, k_or_t_coef),
                ] {
                    if k_coef / b_coef - m_coef / a_coef != rat!(0) {
                        continue;
                    }

                    if t_coef / b_coef - n_coef / a_coef != rat!(0) {
                        continue;
                    }

                    let [a_name, m_name, n_name, k_name, t_name, b_name] =
                        [a, m, n, k, t, b].map(|id| self.get_node_name(id));

                    let Some(dk) = self.get_distance_between(k, m) else {
                        continue;
                    };
                    let Some(dt) = self.get_distance_between(t, n) else {
                        continue;
                    };
                    if dk != dt {
                        continue;
                    }

                    if a_name == Some("KH")
                        && b_name == Some("DMGW")
                        && n_name == Some("BFFC")
                        && m_name == Some("WPRDRM")
                        && k_name == Some("GG")
                    {
                        println!(
                            "a = {:?}, m = {:?}, n = {:?}, k = {:?}, t= {:?}, b = {:?}, dk = {dk:?}, dt = {dt:?}",
                            a_name, m_name, n_name, k_name, t_name, b_name,
                        );
                    }
                    if k_coef + t_coef != rat!(0) && dk != [Rat::ZERO; 2] {
                        dbg!(k_coef, t_coef);
                        continue;
                    }

                    dbg!(a, b);
                    println!("A ={a:?}, B= {b:?}");

                    println!("A Equations:");
                    for eq in a_eqs {
                        eq.print(&self.graph);
                        println!();
                    }
                    println!("B Equations:");
                    for eq in b_eqs {
                        eq.print(&self.graph);
                        println!();
                    }

                    todo!();
                }
            }
        }

        false
    }
    fn is_duplicate(&self, a: NodeIndex, b: NodeIndex) -> bool {
        if a == b {
            return false;
        }
        for a_eq in self
            .related_equations
            .get(&a)
            .map(|x| x.as_slice())
            .unwrap_or_default()
            .iter()
            .copied()
        {
            let a_eq = &self.equations[a_eq];
            let (_, a_coef) = a_eq
                .coefficients
                .iter()
                .copied()
                .find(|x| x.0 == a)
                .unwrap();

            let a_free = a_eq.free;

            'next_b_eq: for b_eq in self
                .related_equations
                .get(&b)
                .map(|x| x.as_slice())
                .unwrap_or_default()
                .iter()
                .copied()
            {
                let b_eq = &self.equations[b_eq];
                if b_eq.coefficients.len() != a_eq.coefficients.len() {
                    continue;
                }
                if b_eq == a_eq {
                    continue;
                }
                let (_, b_coef) = b_eq
                    .coefficients
                    .iter()
                    .copied()
                    .find(|x| x.0 == b)
                    .unwrap();

                let k = a_coef / b_coef;
                let b_free = b_eq.free.map(|x| x * k);
                if b_free != a_free {
                    continue;
                }
                // TODO: Handle these cases
                // 0 = 2 * DVSB + JT + MWCQN                                                                                              ▐
                // 0 = JT + MWCQN - 2 * RDQHV

                for (a, b) in a_eq.coefficients.iter().copied().filter(|x| x.0 != a).zip(
                    b_eq.coefficients
                        .iter()
                        .copied()
                        .filter(|y| y.0 != b)
                        .map(|x| (x.0, x.1 * k)),
                ) {
                    if a.0 != b.0 {
                        continue 'next_b_eq;
                    }
                    if a.1 != b.1 {
                        continue 'next_b_eq;
                    }
                }
                if false {
                    println!(
                        "Equations for {} and {}",
                        self.unsafe_get_node_name(a),
                        self.unsafe_get_node_name(b)
                    );
                    a_eq.print(&self.graph);
                    println!();
                    b_eq.print(&self.graph);
                    println!();
                }
                return true;
            }
        }

        if self.is_transitive_duplicate(a, b) {
            return true;
        }

        // DMGW in the middle of GG and RJCGDC
        // WPRDRM = GG + 147,118
        // BFFC = RJCGDC + (147,118)
        // KH in the middle of WPRDRM and BFFC

        false
    }

    fn calculate_position(&mut self, node_index: NodeIndex) -> Option<IVec2> {
        assert!(self.calculating.is_empty());
        Self::inner_calculate_position(
            &mut self.graph,
            &self.related_equations,
            &self.equations,
            &mut self.calculating,
            node_index,
        )
    }

    fn get_node_name(&self, index: NodeIndex) -> Option<&str> {
        self.graph
            .node_weight(index)
            .unwrap()
            .names
            .first()
            .copied()
    }

    fn unsafe_get_node_name(&self, index: NodeIndex) -> &str {
        self.get_node_name(index).unwrap()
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
        related_equations: &HashMap<NodeIndex, Vec<usize>>,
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
                    let res = Self::inner_calculate_position(
                        graph,
                        related_equations,
                        equations,
                        calculating,
                        ind,
                    );
                    // println!("Found for {}", self.get_node_name(ind));
                    res
                }
            }};
        }

        'eq: for equation in related_equations
            .get(&node_index)
            .map(|x| x.as_slice())
            .unwrap_or_default()
            .iter()
            .copied()
            .map(|ind| &equations[ind])
        {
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

        let node_indices = self
            .graph
            .node_indices()
            .filter(|x| self.get_node_name(*x).is_some())
            .collect_vec();

        for n in &node_indices {
            self.calculate_position(*n);
        }

        let unknown_cnt = node_indices
            .iter()
            .copied()
            .filter(|x| self.get_position(*x).is_none())
            .count();
        println!("Unknown {unknown_cnt}");

        let displayed_node_id = node_indices
            .iter()
            .copied()
            .map(|n| {
                (
                    n,
                    saved_graph.add_node(format!("{}", self.unsafe_get_node_name(n))),
                )
            })
            .collect::<HashMap<_, _>>();
        let node_from_displayed = displayed_node_id
            .iter()
            .map(|x| (x.1, x.0))
            .collect::<HashMap<_, _>>();

        for r in self.equations.iter() {
            let has_unknown_position = r.related_nodes().any(|n| self.get_position(n).is_none());
            if !has_unknown_position {
                continue;
            }
            let between_node = saved_graph.add_node(format!("+{:?},{:?}=0", r.free[0], r.free[1]));

            for (n, coef) in &r.coefficients {
                let n = displayed_node_id.get(&n).copied().unwrap();
                saved_graph.add_edge(between_node, n, format!("{:?}", coef));
            }
        }
        let get_node_attrs = |_, (b, label): (NodeIndex, &String)| {
            if let Some(b) = node_from_displayed.get(&b) {
                let b = **b;
                if let Some(_) = self.get_position(b) {
                    format!(
                        r##"label="{}"; style="filled"; fillcolor="#1e1e1e"; fontcolor="#ffffff" "##,
                        label
                    )
                } else {
                    format!(r#"label="{}""#, label)
                }
            } else {
                if label.starts_with("+") {
                    format!(
                        r##"style="filled"; fillcolor="#eaeaea"; fontcolor="#fff" label="{label}""##
                    )
                } else {
                    format!(r#"label="{}""#, label)
                }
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

    let mut res = CoordGraph {
        graph,
        node_id_by_name,
        equations,
        calculating: Default::default(),
        related_equations: Default::default(),
    };

    res.recalculated_related_equations();

    Ok(res)
}

#[derive(Debug, Clone, Eq)]
struct Equation {
    free: [Rat; 2],
    coefficients: Vec<(NodeIndex, Rat)>,
}

impl std::cmp::Ord for Equation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        for (a, b) in self
            .coefficients
            .iter()
            .copied()
            .zip(other.coefficients.iter().copied())
        {
            if a.0 != b.0 {
                return a.0.cmp(&b.0);
            }
            if a.1 != b.1 {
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
    fn print(&self, graph: &InnerGraph) {
        print!("0 =");
        if self.free != [rat!(0); 2] {
            print!(" {:?},{:?}", self.free[0], self.free[1]);
        }
        for (i, (n, c)) in self.coefficients.iter().copied().enumerate() {
            let should_print_sign = self.free != [rat!(0); 2] || i > 0 || c < rat!(0);
            if should_print_sign {
                if c > rat!(0) {
                    print!(" + ");
                } else {
                    print!(" - ");
                }
            }
            let pos_c = if c > rat!(0) { c } else { c * rat!(-1) };
            if pos_c == rat!(1) {
                if !should_print_sign {
                    print!(" ");
                }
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

        let mut min_coef = coefficients
            .iter()
            .map(|x| if x.1 < rat!(0) { x.1 * rat!(-1) } else { x.1 })
            .min()
            .unwrap();

        if coefficients.first().map(|x| x.1).unwrap() < rat!(0) {
            min_coef *= rat!(-1);
        }

        if min_coef != rat!(1) {
            for (_, c) in coefficients {
                *c /= min_coef;
            }
            self.free = self.free.map(|x| x / min_coef);
        }
    }

    fn rename(&mut self, old_name: NodeIndex, new_name: NodeIndex) -> bool {
        if let Some((n, _)) = self.coefficients.iter_mut().find(|x| x.0 == old_name) {
            *n = new_name;
            self.normalize();
            true
        } else {
            false
        }
    }

    fn get_coefficient(&self, a: NodeIndex) -> Option<Rat> {
        self.coefficients.iter().find(|x| x.0 == a).map(|x| x.1)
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
