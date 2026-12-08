use advent_utils::glam::IVec2;
use advent_utils::math::{Equations, Rat};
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
    format!("{:?},{:?}", position[0], position[1])
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();

    loop {
        let mut changes = 0;
        let duplicate_pairs = graph.get_duplicate_pair().collect_vec();
        changes += duplicate_pairs.len();
        for (a, b) in duplicate_pairs {
            graph.rename(a, b);
        }
        // let new_equations = graph.infer_transitive_distances();
        // changes += graph.add_equations(new_equations);
        // let new_equations = graph.infer_paralelograms();
        // changes += graph.add_equations(new_equations);
        // let new_equations = graph.infer_triangles();
        // changes += graph.add_equations(new_equations);
        if changes == 0 {
            break;
        }
        // println!("Changed: {changes}");
    }

    // let bbc_id = graph.get_node_index_by_name("BBC").unwrap();
    // let hpc_id = graph.get_node_index_by_name("HPC").unwrap();
    // println!("Equations:");
    // for id in [bbc_id, hpc_id] {
    //     println!("Id={id:?}");
    //     // SHPDGP + BBC - 2 * GGDTR
    //     for (i, eq) in graph.iter_equations_by_node_id(id) {
    //         print!("[{i}]: ");
    //         eq.print(&graph.graph);
    //         println!();
    //     }
    // }

    if false {
        graph.print_all_equations();
    }

    // if false {
    let dot_path = std::path::PathBuf::from_str("graph.dot").unwrap();
    graph.save_as_dot(dot_path.as_path());
    // }

    let position = graph.smart_calculation_by_name("X");

    // graph.render_into(path.as_path()).unwrap();
    if let Some(position) = position {
        format!("{:?},{:?}", position[0], position[1])
    } else {
        "".to_owned()
    }
}

struct Node<'t> {
    names: Vec<&'t str>,
    position: Option<[Rat; 2]>,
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
    related_equations: HashMap<NodeIndex, Vec<usize>>,
    calculating: HashSet<NodeIndex>,
}

fn print_system_row(lefts: &[Vec<Rat>], rights: Vec<Rat>, i_iter: impl Iterator<Item = usize>) {
    for i in i_iter {
        print!("[{i}]");
        let mut ptr = 0;
        let left = &lefts[i];
        while ptr < left.len() {
            let v = left[ptr];
            if v != rat!(0) {
                print!(" {v:?}");
                ptr += 1;
                continue;
            }
            let cnt = left[ptr..].iter().take_while(|x| **x == rat!(0)).count();
            if cnt <= 7 {
                for _ in 0..cnt {
                    print!(" 0")
                }
            } else {
                print!(" 0 (...{}...) 0", cnt - 2);
            }
            ptr += cnt;
        }
        println!(" = {:?}", rights[i]);
    }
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

    fn recalculated_related_equations(
        related_equations: &mut HashMap<NodeIndex, Vec<usize>>,
        equations: &[Equation],
    ) {
        for v in related_equations.values_mut() {
            v.clear();
        }
        for (ind, eq) in equations.iter().enumerate() {
            for n in eq.related_nodes() {
                related_equations.entry(n).or_default().push(ind);
            }
        }
    }
    fn calculate_position_by_name(&mut self, name: &str) -> Option<[Rat; 2]> {
        let node_id = self.get_node_index_by_name(name)?;

        self.calculate_position(node_id)
    }

    fn smart_calculation_by_name(&mut self, name: &str) -> Option<[Rat; 2]> {
        for n in self.graph.node_indices() {
            self.calculate_position(n);
        }

        let node_id = self.get_node_index_by_name(name)?;

        self.solve_for(node_id)
    }

    fn solve_for(&self, node_index: NodeIndex) -> Option<[Rat; 2]> {
        let mut x_index = HashMap::new();
        let mut node_index_by_var_index = HashMap::new();

        for n in pathfinding::prelude::dfs_reach(node_index, |&x| {
            self.iter_equations_by_node_id(x)
                .flat_map(move |(_, eq)| eq.related_nodes().filter(move |y| *y != x))
        }) {
            let ind = x_index.len() * 2;
            x_index.insert(n, ind);
            node_index_by_var_index.insert(ind, n);
            node_index_by_var_index.insert(ind + 1, n);
        }
        let vars_len = x_index.len() * 2 + 1;
        let unit_var_index = vars_len - 1;

        let mut lefts: Vec<Vec<Rat>> = Vec::with_capacity(vars_len);
        let mut rights: Vec<Rat> = Vec::with_capacity(vars_len);

        {
            let mut left = vec![rat!(0); vars_len];
            left[unit_var_index] = rat!(1);
            lefts.push(left);
            rights.push(rat!(1));
        }

        {
            for (n, i) in x_index.iter().map(|(x, i)| (*x, *i)) {
                if let Some(pos) = self.get_position(n) {
                    {
                        let mut left = vec![rat!(0); vars_len];
                        left[i] = rat!(1);
                        lefts.push(left);
                        rights.push(pos[0]);
                    }
                    {
                        let mut left = vec![rat!(0); vars_len];
                        left[i + 1] = rat!(1);
                        lefts.push(left);
                        rights.push(pos[1]);
                    }
                }
            }
        }
        {
            for eq in self
                .equations
                .iter()
                .filter(|eq| eq.related_nodes().all(|x| x_index.contains_key(&x)))
            {
                let mut new_lefts = [vec![Rat::ZERO; vars_len], vec![Rat::ZERO; vars_len]];
                let new_rights = [Rat::ZERO, Rat::ZERO];
                new_lefts[0][unit_var_index] = eq.free[0];
                new_lefts[1][unit_var_index] = eq.free[1];
                for (n, c) in eq.coefficients.iter().copied() {
                    if let Some(pos) = self.get_position(n) {
                        new_lefts[0][unit_var_index] += pos[0] * c;
                        new_lefts[1][unit_var_index] += pos[1] * c;
                        continue;
                    }
                    let offset = x_index.get(&n).copied().unwrap();
                    new_lefts[0][offset] = c;
                    new_lefts[1][offset + 1] = c;
                }
                for (a, b) in new_lefts.into_iter().zip(new_rights.into_iter()) {
                    lefts.push(a);
                    rights.push(b);
                }
            }
        }

        let mut lefts_mut = lefts.iter_mut().map(|x| x.as_mut()).collect_vec();

        let x = Equations {
            lefts: lefts_mut.as_mut_slice(),
            rights: rights.as_mut_slice(),
        }
        .solve();

        let ind = x_index.get(&node_index).copied().unwrap();
        if let Err(e) = x {
            println!("{e:?}");
            println!("Equations: {}", lefts.len());
            println!("Vars: {}", vars_len);
            println!("X_var={}", ind);
            println!("Y_var={}", ind + 1);
            print_system_row(
                &lefts,
                rights,
                (0..lefts.len()).filter(|i| {
                    [ind, ind + 1, 2, 3, 1234]
                        .iter()
                        .any(|x| lefts[*i][*x] != rat!(0))
                }),
            );

            let mut rest_sum = [Rat::ZERO; 2];

            for offset in [0, 1] {
                for (i, left_v) in lefts[offset].iter().enumerate() {
                    if i % 2 != offset || i == ind || i == ind + 1 || left_v.is_zero() {
                        continue;
                    }
                    if i == unit_var_index {
                        rest_sum[0] += *left_v;
                        continue;
                    }
                    if i == unit_var_index + 1 {
                        rest_sum[1] += *left_v;
                        continue;
                    }
                    let another_node_index = node_index_by_var_index.get(&i).copied().unwrap();
                    if let Some(pos) = self.get_position(another_node_index) {
                        rest_sum[offset] += pos[offset] * *left_v;
                        continue;
                    } else {
                        println!(
                            "{} is undefined",
                            self.get_node_name(another_node_index).unwrap()
                        );
                        continue;
                    }
                    dbg!(rest_sum, offset, i, left_v, node_index);

                    todo!()
                }
            }
            return None;
        }

        return Some([rights[ind], rights[ind + 1]]);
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

        self.equations = self
            .equations
            .drain(..)
            .flat_map(|x| x.rename(old_node_index, new_node_index).map(|(s, _)| s))
            .collect_vec();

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
            names.sort_by(|a, b| match (*a, *b) {
                ("X", _) => std::cmp::Ordering::Less,
                (_, "X") => std::cmp::Ordering::Greater,
                (s1, s2) => s1.cmp(s2),
            });
            names.dedup();
        }

        Self::recalculated_related_equations(&mut self.related_equations, &self.equations);

        new_node_index
    }

    #[allow(dead_code)]
    fn get_distance_between(&self, u_id: NodeIndex, v_id: NodeIndex) -> Option<[Rat; 2]> {
        if u_id == v_id {
            return Some([Rat::ZERO; 2]);
        }
        if let Some(u) = self.get_position(u_id)
            && let Some(v) = self.get_position(v_id)
        {
            let x = v[0] - u[0];
            let y = v[1] - u[1];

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

    fn add_equations(&mut self, eqs: Vec<Equation>) -> usize {
        let mut added = 0;

        for eq in eqs {
            if self.equations.contains(&eq) {
                continue;
            }
            self.equations.push(eq);
            added += 1;
        }

        Self::recalculated_related_equations(&mut self.related_equations, &self.equations);
        added
    }

    #[allow(dead_code)]
    fn infer_triangles(&self) -> Vec<Equation> {
        let mut res = Vec::new();
        for a_eq in self.equations.iter().filter_map(|x| x.as_distance()) {
            let ([(p0, d0), (p1, d1)], v0) = a_eq;

            for [(pa, a), (pb, b1)] in [[(p0, d0), (p1, d1)], [(p1, d1), (p0, d0)]] {
                for b_eq in self
                    .iter_equations_by_node_id(pb)
                    .filter_map(|(_, e)| e.as_distance())
                    .filter(|eq| eq.0[0].0 != pa && eq.0[1].0 != pa)
                    .map(|eq| {
                        if eq.0[0].0 == pb {
                            return eq;
                        }
                        if eq.0[1].0 == pb {
                            return ([eq.0[1], eq.0[0]], eq.1);
                        }
                        unreachable!()
                    })
                {
                    let ([(_, b2), (pc, c)], v1) = b_eq;
                    // pa * a + pb * b           + v0 = 0
                    //          pb * b2 + pc * c + v1 = 0

                    // pa * a / b + pb           + v0 / b = 0
                    //              pb + pc * c / b2 + v1 / b2 = 0
                    // pa * (a/b) + (v0 / b) - pc * (c / b2) - (v1/b2)

                    // a * pa + b1 * pb + v0 = 0
                    // b2  * pb + c  * pc + v1 = 0

                    if b1 == rat!(0) {
                        // a * pa + v0 = 0
                        // b2  * pb + c  * pc + v1 = 0
                        continue;
                    }
                    if b2 == rat!(0) {
                        // a * pa + b1 * pb + v0 = 0
                        // c  * pc + v1 = 0
                        continue;
                    }

                    let new_a = a / b1;
                    assert_ne!(new_a, rat!(0));
                    let new_c = -c / b2;
                    assert_ne!(new_c, rat!(0));
                    let new_v = [0, 1].map(|i| v0[i] / b1 - v1[i] / b2);

                    res.push(Equation::new(new_v, vec![(pa, new_a), (pc, new_c)]))
                }
            }
        }
        res.into_iter().flatten().collect_vec()
    }
    fn infer_paralelograms(&self) -> Vec<Equation> {
        let mut res = Vec::new();

        // a in between

        for eq in self.equations.iter().filter_map(|x| x.as_middle()) {
            let [(pa, a), (pb, b), (pc, c)] = eq;
            assert_eq!(a, rat!(2));
            assert_eq!(b, rat!(-1));
            assert_eq!(c, rat!(-1));

            for eq2 in self
                .iter_equations_by_node_id(pa)
                .filter_map(|(_, eq)| eq.as_middle())
                .filter(|eq| eq[0].0 == pa && eq[1].0 != pb && eq[2].0 != pc)
            {
                let [_, (pd, d), (pe, e)] = eq2;
                // pa in middle of pb and pc
                // pa in middle of pd and pe
                // C - E - D + B = 0
                // C - D - E + B = 0
                if let Some(eq) = Equation::new(
                    [Rat::ZERO; 2],
                    vec![(pc, rat!(1)), (pe, rat!(-1)), (pd, rat!(-1)), (pb, rat!(1))],
                ) {
                    res.push(eq);
                }
            }
        }

        res
    }
    fn infer_transitive_distances(&self) -> Vec<Equation> {
        let mut res = Vec::new();

        let possible_zero_eq = self
            .equations
            .iter()
            .filter_map(|x| x.as_between())
            .collect_vec();

        for eq in possible_zero_eq {
            for order in [
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ] {
                let [(pa, a), (pb, b1), (pc, c1)] = order.map(|i| eq[i]);
                if a.abs() != rat!(2) {
                    continue;
                }
                if b1.abs() * rat!(a.signum()) != rat!(-1) {
                    continue;
                }
                if c1.abs() * rat!(a.signum()) != rat!(-1) {
                    continue;
                }

                let possible_one_eq = self
                    .iter_equations_by_node_id(pb)
                    .filter_map(|(_, e)| e.as_distance())
                    .filter_map(|([(pf_or_pb, f1_or_b2), (pb_or_pf, b2_or_f1)], v0)| {
                        if pf_or_pb == pb {
                            return Some(([(pb_or_pf, b2_or_f1), (pf_or_pb, f1_or_b2)], v0));
                        }
                        if pb_or_pf == pb {
                            return Some(([(pf_or_pb, f1_or_b2), (pb_or_pf, b2_or_f1)], v0));
                        }
                        unreachable!()
                    })
                    .collect_vec();

                for eq in possible_one_eq {
                    let ([(pf, f1), (_, b2)], v0) = eq;
                    let possible_two_equations = self
                        .iter_equations_by_node_id(pf)
                        .filter_map(|(_, e)| e.as_between())
                        .flat_map(|eq| {
                            if eq[0].0 == pf {
                                return [[eq[0], eq[1], eq[2]], [eq[0], eq[2], eq[1]]];
                            }
                            if eq[1].0 == pf {
                                return [[eq[1], eq[2], eq[0]], [eq[1], eq[0], eq[2]]];
                            }
                            if eq[2].0 == pf {
                                return [[eq[2], eq[0], eq[1]], [eq[2], eq[1], eq[0]]];
                            }
                            unreachable!()
                        })
                        .collect_vec();
                    for eq in possible_two_equations {
                        let [(_, f2), (pe, e), (pd, d)] = eq;
                        let k0 = b1 / a;
                        if k0 != f2 / e {
                            continue;
                        }
                        let k1 = c1 / a;
                        if k1 != d / e {
                            continue;
                        }

                        let possible_third_eq = self
                            .iter_equations_by_node_id(pd)
                            .filter_map(|(_, eq)| {
                                if eq.related_nodes().contains(&pc) {
                                    eq.as_distance()
                                } else {
                                    None
                                }
                            })
                            .map(|eq| {
                                if eq.0[0].0 == pd {
                                    return eq;
                                }
                                if eq.0[1].0 == pd {
                                    return ([eq.0[1], eq.0[0]], eq.1);
                                }
                                unreachable!()
                            })
                            .collect_vec();

                        for eq in possible_third_eq {
                            let ([(_, d2), (_, c2)], v1) = eq;

                            let mut ok = true;
                            ok &= e.abs() == rat!(2);
                            let se = rat!(e.signum());
                            ok &= f2 * se == rat!(-1);
                            ok &= d * se == rat!(-1);
                            ok &= f1.abs() == rat!(1);
                            ok &= b2.abs() == rat!(1);
                            ok &= d2.abs() == rat!(1);
                            ok &= c2.abs() == rat!(1);
                            ok &= f1 == -b2;
                            ok &= d2 == -c2;

                            // (0) a*A + b1*B + c1*C = 0
                            // (2) e*E + f2*F + d*D = 0
                            // (1) f1*F + b2*B + <V0> = 0
                            // (3) d2*D + c2*C + <V1> = 0

                            // at This point A at center of B and C
                            if ok {
                                // (1) F - B + v0*f1 = 0
                                let f_minus_b = v0.map(|x| x * f1);
                                // f_minus_b - E + A = 0
                                // B-C-F+D=

                                res.push(Equation::new(
                                    f_minus_b,
                                    vec![(pa, Rat::ONE), (pe, Rat::MINUS_ONE)],
                                ));
                                res.push(Equation::new(
                                    [Rat::ZERO; 2],
                                    vec![
                                        (pb, Rat::ONE),
                                        (pd, Rat::ONE),
                                        (pf, Rat::MINUS_ONE),
                                        (pc, Rat::MINUS_ONE),
                                    ],
                                ));
                                continue;
                            }

                            // (0) a*A + b1*B + c1*C = 0
                            // (1) f1*F + b2*B + <V0> = 0
                            // (2) e*E + f2*F + d*D = 0
                            // (3) d2*D + c2*C + <V1> = 0

                            println!("(0) {a:?}*A + {b1:?}*B + {c1:?}*C = 0");
                            println!("(1) {f1:?}*F + {b2:?}*B + <{:?}, {:?}> = 0", v0[0], v0[1]);
                            println!("(2) {e:?}*E + {f2:?}*F + {d:?}*D = 0");
                            println!("(3) {d2:?}*D + {c2:?}*C + <{:?}, {:?}> = 0", v1[0], v1[1]);

                            println!();
                            if v0 == v1 {
                                println!(
                                    r##"/* v0 = [rat!({:?}), rat!({:?})];v1= [rat!({:?}), rat!({:?})] */
    if a == rat!({a:?})
        && b1 == rat!({b1:?})
        && c1 == rat!({c1:?})
        && f1 == rat!({f1:?})
        && b2 == rat!({b2:?})
        && f2 == rat!({f2:?})
        && e == rat!({e:?})
        && d == rat!({d:?})
        && d2 == rat!({d2:?})
        && c2 == rat!({c2:?})
        && v0 == v1
    {{
        dbg!(
        pa, a, pb, b1, pc, c1, pf, f1, b2, v0, f2, pe, e, pd, d, d2, c2, v1
        );
        continue;
    }}"##,
                                    v0[0], v0[1], v1[0], v1[1]
                                );
                            } else if v0 == v1.map(|x| -x) {
                                println!(
                                    r##"/* v0 = [rat!({:?}), rat!({:?})];v1= [rat!({:?}), rat!({:?})] */
    if a == rat!({a:?})
        && b1 == rat!({b1:?})
        && c1 == rat!({c1:?})
        && f1 == rat!({f1:?})
        && b2 == rat!({b2:?})
        && f2 == rat!({f2:?})
        && e == rat!({e:?})
        && d == rat!({d:?})
        && d2 == rat!({d2:?})
        && c2 == rat!({c2:?})
        && v0 == v1.map(|x| -x)
    {{
        dbg!(
        pa, a, pb, b1, pc, c1, pf, f1, b2, v0, f2, pe, e, pd, d, d2, c2, v1
        );
        continue;
    }}"##,
                                    v0[0], v0[1], v1[0], v1[1]
                                );
                            } else {
                                println!(
                                    r##"/* v0 = [rat!({:?}), rat!({:?})];v1= [rat!({:?}), rat!({:?})] */
    if a == rat!({a:?})
        && b1 == rat!({b1:?})
        && c1 == rat!({c1:?})
        && f1 == rat!({f1:?})
        && b2 == rat!({b2:?})
        && f2 == rat!({f2:?})
        && e == rat!({e:?})
        && d == rat!({d:?})
        && d2 == rat!({d2:?})
        && c2 == rat!({c2:?})
    {{
        dbg!(
        pa, a, pb, b1, pc, c1, pf, f1, b2, v0, f2, pe, e, pd, d, d2, c2, v1
        );
        continue;
    }}"##,
                                    v0[0], v0[1], v1[0], v1[1]
                                );
                            }

                            // dbg!(
                            //     pa, a, pb, b1, pc, c1, pf, f1, b2, v0, f2, pe, e, pd, d, d2, c2, v1
                            // );
                            todo!();
                        }
                    }
                }
            }
        }

        // (0) a*A + b1*B + c1*C = 0
        // (1) f1*F + b2*B + <V0> = 0
        // (2) e*E + f2*F + d*D = 0
        // (3) d2*D + c2*C + <V1> = 0

        res.into_iter().flatten().collect_vec()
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

        // DMGW in the middle of GG and RJCGDC
        // WPRDRM = GG + 147,118
        // BFFC = RJCGDC + (147,118)
        // KH in the middle of WPRDRM and BFFC

        false
    }

    fn calculate_position(&mut self, node_index: NodeIndex) -> Option<[Rat; 2]> {
        assert!(self.calculating.is_empty());
        Self::inner_calculate_position(
            &mut self.graph,
            &mut self.related_equations,
            &mut self.equations,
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
        related_equations: &mut HashMap<NodeIndex, Vec<usize>>,
        equations: &mut Vec<Equation>,
        calculating: &mut HashSet<NodeIndex>,
        node_index: NodeIndex,
    ) -> Option<[Rat; 2]> {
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

        let pos = related_equations
            .get(&node_index)
            .map(|x| x.as_slice())
            .unwrap_or_default()
            .iter()
            .copied()
            .collect_vec()
            .into_iter()
            .find_map(|ind| {
                let mut my_coef = rat!(0);
                let eq = &equations[ind];
                let mut sum_without_self = eq.free;
                let coefs = eq.coefficients.iter().copied().collect_vec();
                for (other_node_index, coef) in coefs {
                    if other_node_index == node_index {
                        my_coef = coef;
                        continue;
                    }
                    let Some(res) = find_pos!(other_node_index) else {
                        return None;
                    };
                    sum_without_self = [0, 1].map(|ind| res[ind] * coef + sum_without_self[ind]);
                }
                assert_ne!(my_coef, rat!(0));
                //  + self * pos = -sum_without
                // pos = sum_without / self

                let pos = [0, 1].map(|p| -sum_without_self[p] / my_coef);

                Some(pos)
            });

        if let Some(pos) = pos {
            graph.node_weight_mut(node_index).unwrap().position = Some(pos);
        }

        calculating.remove(&node_index);
        pos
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
            .filter(|x| {
                self.iter_equations_by_node_id(*x)
                    .any(|(_, eq)| eq.related_nodes().any(|x| self.get_position(x).is_none()))
            })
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
            let between_node = saved_graph.add_node(format!("0",));

            if r.free != [Rat::ZERO; 2] {
                let shift_node = saved_graph.add_node(format!("{:?},{:?}", r.free[0], r.free[1]));
                saved_graph.add_edge(between_node, shift_node, format!("1"));
            }

            for (n, coef) in &r.coefficients {
                let Some(n) = displayed_node_id.get(&n).copied() else {
                    continue;
                };
                saved_graph.add_edge(between_node, n, format!("{:?}", coef));
            }
        }
        let get_node_attrs = |_, (b, label): (NodeIndex, &String)| {
            if let Some(b) = node_from_displayed.get(&b) {
                let b = **b;
                if let Some(p) = self.get_position(b) {
                    format!(
                        r##"label="{} ({:?}, {:?})"; style="filled"; fillcolor="#1e1e1e"; fontcolor="#ffffff" "##,
                        label, p[0], p[1]
                    )
                } else {
                    format!(r#"label="{}""#, label)
                }
            } else {
                if label.starts_with("0") {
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
            &[],
            &|_, e| format!(r##"label="{}"; minlen="4" "##, e.weight()),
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

    let mut res = CoordGraph {
        graph,
        node_id_by_name,
        equations,
        calculating: Default::default(),
        related_equations: Default::default(),
    };

    CoordGraph::recalculated_related_equations(&mut res.related_equations, &res.equations);

    Ok(res)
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
    fn as_between(&self) -> Option<[(NodeIndex, Rat); 3]> {
        if self.free != [Rat::ZERO; 2] {
            return None;
        }
        if self.coefficients.len() != 3 {
            return None;
        }
        let mut entries = self.coefficients.as_array::<3>().copied().unwrap();

        entries.sort_unstable_by_key(|(_, a)| *a);
        entries.reverse();

        if entries[0].1.signum() < 0 {
            for (_, b) in entries.iter_mut() {
                *b = -*b;
            }
        }

        Some(entries.map(|x| (x.0, x.1)))
    }

    fn as_middle(&self) -> Option<[(NodeIndex, Rat); 3]> {
        if let Some(res) = self.as_between() {
            if res[0].1 != rat!(2) {
                return None;
            }
            if res[1].1 != rat!(-1) {
                return None;
            }

            if res[2].1 != rat!(-1) {
                return None;
            }
            return Some(res);
        } else {
            None
        }
    }

    fn as_distance(&self) -> Option<([(NodeIndex, Rat); 2], [Rat; 2])> {
        if self.free == [Rat::ZERO; 2] {
            return None;
        }
        if self.coefficients.len() != 2 {
            return None;
        }
        let [a, b] = self.coefficients.as_slice() else {
            unreachable!()
        };

        Some(([(a.0, a.1), (b.0, b.1)], self.free))
    }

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
        .unwrap()
    }

    fn distance(a: NodeIndex, b: NodeIndex, a_minus_b: IVec2) -> Self {
        // a - a_minus_b - b = 0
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

    fn rename(mut self, old_name: NodeIndex, new_name: NodeIndex) -> Option<(Self, bool)> {
        if let Some((n, _)) = self.coefficients.iter_mut().find(|x| x.0 == old_name) {
            *n = new_name;
            self = self.normalize()?;
            Some((self, true))
        } else {
            Some((self, false))
        }
    }

    #[allow(dead_code)]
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
