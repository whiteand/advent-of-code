use advent_utils::glam::{IVec2, Vec2};
use advent_utils::math::Rat;
use petgraph::dot::{Config, Dot};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use advent_utils::{rat, winnow};
use itertools::{Either, Itertools};
use petgraph::graph::NodeIndex;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();
    while graph.infer_relations() > 0 {}
    let position = graph
        .calculate_position(graph.get_node_index_by_name("SHOVEL").unwrap())
        .unwrap();
    format!("{},{}", position.x, position.y)
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> String {
    let mut graph = parse_graph(file_content).unwrap();

    while graph.infer_relations() > 0 {}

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
        if let Some(p) = self.get_position(node_index) {
            return Some(p);
        }
        if self.calculating.contains(&node_index) {
            return None;
        }
        self.calculating.insert(node_index);

        // println!("Searching for {}", self.get_node_name(node_index));

        macro_rules! find_pos {
            ($a:expr) => {{
                let ind = $a;
                if self.calculating.contains(&ind) {
                    None
                } else if let Some(p) = self.get_position(ind) {
                    Some(p)
                } else {
                    let res = self.calculate_position(ind);
                    // println!("Found for {}", self.get_node_name(ind));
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
                        self.calculating.remove(&node_index);
                        return Some(pos);
                    }
                    if b == node_index {
                        let Some(a_pos) = find_pos!(a) else {
                            continue;
                        };
                        let pos = a_pos - a_minus_b;
                        self.set_pos(node_index, pos);
                        self.calculating.remove(&node_index);
                        return Some(pos);
                    }
                }
                Restriction::Linear {
                    a,
                    b,
                    ka,
                    kb,
                    c: a_ka_plus_b_kb,
                } => {
                    // a_ka_plus_b_kb_pos = a_pos * ka + b_pos * kb
                    if a_ka_plus_b_kb == node_index
                        && let Some(a_pos) = find_pos!(a)
                        && let Some(b_pos) = find_pos!(b)
                    {
                        // x = a_pos * ka + b_pos * kb
                        let pos_x: i32 = (rat!(a_pos.x) * ka + rat!(b_pos.x) * kb)
                            .try_into()
                            .unwrap();
                        let pos_y: i32 = (rat!(a_pos.y) * ka + rat!(b_pos.y) * kb)
                            .try_into()
                            .unwrap();
                        let pos = IVec2::new(pos_x, pos_y);
                        self.set_pos(node_index, pos);
                        self.calculating.remove(&node_index);
                        return Some(pos);
                    }

                    if b == node_index
                        && let Some(a_ka_plus_b_kb_pos) = find_pos!(a_ka_plus_b_kb)
                        && let Some(a_pos) = find_pos!(a)
                    {
                        // x = (a_ka_plus_b_kb_pos - a_pos * ka) * 1/  kb=  x
                        let pos_x: i32 = ((rat!(a_ka_plus_b_kb_pos.x) - rat!(a_pos.x) * ka) / kb)
                            .try_into()
                            .unwrap();
                        let pos_y: i32 = ((rat!(a_ka_plus_b_kb_pos.y) - rat!(a_pos.y) * ka) / kb)
                            .try_into()
                            .unwrap();
                        let pos = IVec2::new(pos_x, pos_y);
                        self.set_pos(node_index, pos);
                        self.calculating.remove(&node_index);
                        return Some(pos);
                    }
                    if a == node_index
                        && let Some(a_ka_plus_b_kb_pos) = find_pos!(a_ka_plus_b_kb)
                        && let Some(b_pos) = find_pos!(b)
                    {
                        // x = (a_ka_plus_b_kb_pos - a_pos * ka) * 1/  kb=  x
                        let pos_x: i32 = ((rat!(a_ka_plus_b_kb_pos.x) - rat!(b_pos.x) * kb) / ka)
                            .try_into()
                            .unwrap();
                        let pos_y: i32 = ((rat!(a_ka_plus_b_kb_pos.y) - rat!(b_pos.y) * kb) / ka)
                            .try_into()
                            .unwrap();
                        let pos = IVec2::new(pos_x, pos_y);
                        self.set_pos(node_index, pos);
                        self.calculating.remove(&node_index);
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

    fn set_pos(&mut self, node_index: NodeIndex, pos: IVec2) -> bool {
        let old = self.graph.node_weight(node_index).unwrap().position;
        if let Some(old) = old {
            if old == pos {
                return false;
            }
            // println!("Contradiction: {node_index:?} {old:?} {pos:?}");
            return false;
        }

        self.graph.node_weight_mut(node_index).unwrap().position = Some(pos);
        true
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

        let unknown_cnt = self
            .graph
            .node_indices()
            .filter(|x| self.get_position(*x).is_none())
            .count();
        println!("Unknown {unknown_cnt}");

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
                Restriction::Linear {
                    a,
                    b,
                    c: a_ka_plus_b_kb,
                    ka,
                    kb,
                } => {
                    let between_node = saved_graph.add_node(format!("+"));
                    saved_graph.add_edge(a_ka_plus_b_kb, between_node, format!("="));
                    saved_graph.add_edge(between_node, a, format!("{}/{}", ka.top, ka.bottom));
                    saved_graph.add_edge(between_node, b, format!("{}/{}", kb.top, kb.bottom));
                }
            }
        }
        let get_node_attrs = |_, (b, label)| {
            if label == "between" {
                format!(r##"style="filled"; fillcolor="#eaeaea"; fontcolor="#fff" label="+""##)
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
        let mut added = 0;

        let betweens = self
            .restrictions
            .iter()
            .filter_map(|x| match x {
                Restriction::Linear {
                    c: a_ka_plus_b_kb,
                    a,
                    b,
                    ka,
                    kb,
                } => Some((*a_ka_plus_b_kb, *a, *b, *ka, *kb)),
                _ => None,
            })
            .collect_vec();

        for [(ps, pa, pb, pka, pkb), (ns, na, nb, nka, nkb)] in
            betweens.iter().copied().array_combinations::<2>()
        {
            assert_ne!(ps, pa);
            assert_ne!(ps, pb);
            assert_ne!(pa, pb);
            assert_ne!(ns, na);
            assert_ne!(ns, nb);
            assert_ne!(na, nb);

            // ps     pa     pb   ns     na     nb
            // 1  | -pka | -pkb |  0 |    0 |    0 |
            // 0  |    0 |    0 |  1 | -nka | -nkb |
            let coefs = [
                [rat!(1), -pka, -pkb, rat!(0), rat!(0), rat!(0)],
                [rat!(0), rat!(0), rat!(0), rat!(1), -nka, -nkb],
            ];
            let vars = [ps, pa, pb, ns, na, nb];

            const PERMUTATIONS_OF_THREE: [[usize; 3]; 6] = [
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ];
            const PERMUTATIONS_2_OF_THREE: [[usize; 2]; 6] =
                [[0, 1], [0, 2], [1, 0], [1, 2], [2, 0], [2, 1]];

            for (f, s) in PERMUTATIONS_OF_THREE
                .into_iter()
                .cartesian_product(PERMUTATIONS_OF_THREE.into_iter())
            {
                // x1 | x2 | x3
                //  a |  b |  c
                //  d |  e |  f

                let s = s.map(|x| x + 3);
                let left_vars = f.map(|i| vars[i]);
                let right_vars = s.map(|i| vars[i]);
                if left_vars != right_vars {
                    continue;
                }
                let [x1, x2, x3] = left_vars;
                let [a, b, c] = f.map(|i| coefs[0][i]);
                let [d, e, f] = s.map(|i| coefs[1][i]);

                // (0) a*x1 + b*x2 + c*x3 = 0
                // (1) d*x1 + e*x2 + f*x3 = 0
                if d != rat!(0) {
                    // (2) d * x1 + e * x2 + f * x3 = 0 | (1) * a / d
                    // (3) a * x1 + e*a/d * x2 + f*a/d * x3 = 0
                    // (4) a*x1 + (e*a/d - b)*x2 + (f*a/d - c)*x3 | (3) - (0)
                    let k0 = (e * a / d - b);
                    let k1 = (f * a / d - c);
                    // (5) k0*x2 + k1*x3 | (3) - (0)

                    if k1 == rat!(0) {
                        // (6) k0*x2 = 0 | (5) when k1 = 0

                        if k0 == rat!(0) {
                            dbg!(k0, k1);
                            todo!();
                        } else {
                            added += self.set_pos(x2, IVec2::ZERO) as usize;
                            // (7) a*x1 + c*x3 = 0
                            // (8) d*x1 + f*x3 = 0
                            // (9) a*x1 + f*a/d*x3 = 0 | (8) * a/d
                            // (10) (f*a/d - c)*x3 = 0
                            if f * a / d - c == rat!(0) {
                                continue;
                            } else {
                                todo!();
                            }
                            continue;
                        }
                    } else {
                        continue;
                    }
                }

                dbg!(a, b, c, d, e, f);
                todo!();
                // // Maybe
                // assert_ne!(d, rat!(0));

                // // a*x1 + b*x2 + c*x3 = 0
                // // d*x1 + e*x2 + f*x3 = 0
                // // d*(a / d)*x1 + e*(a / d)*x2 + f*(a / d)*x3 = 0

                // let k0 = e * (a / d);
                // let k1 = f * (a / d);
                // let k2 = k0 - b;
                // let k3 = k1 - c;
                // // a*x1 + k0*x2 + k1*x3 = 0
                // // a*x1 + b*x2 + c*x3 = 0
                // // k2*x2 + k3*x3 = 0

                // if k3 == rat!(0) {
                //     assert_ne!(k2, rat!(0));
                //     added += self.set_pos(x2, IVec2::ZERO) as usize;

                //     // a*x1 + k1*x3 = 0
                //     // a*x1 + c*x3 = 0
                //     if a == c {
                //         assert_ne!(a, rat!(0));
                //         // x1 + x3 = 0
                //         if d == f {
                //             continue;
                //         }
                //         // TODO: Add usage of this fact.
                //         assert_ne!(d, f);
                //         continue;
                //     } else {
                //         assert_ne!(a, c);
                //         assert_ne!(d, f);
                //         continue;
                //     }
                // }
                // assert_ne!()
                // if k2 == rat!(0) {
                //     // x1 | x2 | x3
                //     //  a |  b |  c
                //     //  d |  e |  f
                //     // k3*x3 = 0
                //     // x3 = 0
                //     // a*x1 + b*x2 = 0
                //     // d*x1 + e*x2 = 0
                //     // d*(a/d)*x1 + e*(a/d)*x2 = 0 | (a/d)*
                //     // a*x1 + b*x2 = 0
                //     // a*x1 + e*(a/d)*x2 = 0 | (0) - (1)
                //     // (b- e*(a/d))*x2 = 0

                //     if b - e * (a / d) != rat!(0) {
                //         added += self.set_pos(x2, IVec2::ZERO) as usize;
                //     }
                //     added += self.set_pos(x3, IVec2::ZERO) as usize;
                //     continue;
                // }

                // // a*x1 + k0*x2 + k1*x3 = 0
                // // a*x1 + b*x2 + c*x3 = 0
                // // k2*x2 + k3*x3 = 0
                // // 1 * x2 = 0

                // assert_ne!(a, rat!(0));
                // assert_ne!(b, rat!(0));
                // assert_ne!(c, rat!(0));
                // assert_ne!(d, rat!(0));
                // assert_ne!(e, rat!(0));
                // assert_ne!(f, rat!(0));
                // assert_ne!(k0, rat!(0));
                // assert_ne!(k1, rat!(0));
                // assert_ne!(k2, rat!(0));
                // assert_ne!(k3, rat!(0));

                // // a*x1 + k0*x2 + k1*x3 = 0
                // // a*x1 + b*x2 + c*x3 = 0
                // // k2*x2 + k3*x3 = 0
                // // -2*x2 + x3 = 0

                // // dbg!(a, b, c, d, e, f, k0, k1, k2, k3);
                // todo!()
            }
            for (f, s) in PERMUTATIONS_2_OF_THREE
                .into_iter()
                .cartesian_product(PERMUTATIONS_2_OF_THREE.into_iter())
            {
                //

                let free_left_var_ind = 3 - f[0] - f[1];
                let free_right_var_ind = 6 - s[0] - s[1];
                let s = s.map(|x| x + 3);
                let left_vars = f.map(|i| vars[i]);
                let right_vars = s.map(|i| vars[i]);
                if left_vars != right_vars {
                    continue;
                }

                let free_left_var = vars[free_left_var_ind];
                let free_right_var = vars[free_right_var_ind];
                if free_left_var == free_right_var {
                    // This case should be handled by the loop above.
                    continue;
                }
                assert_ne!(free_left_var, free_right_var);

                // lv[0] lv[1] fl fr
                //    a     b   c  0
                //    e     f   0  h

                let [a, b] = f.map(|x| coefs[0][x]);
                let [e, f] = f.map(|x| coefs[1][x]);
                let c = coefs[0][free_left_var_ind];
                let h = coefs[1][free_right_var_ind];
                assert_eq!(coefs[0][free_right_var_ind], rat!(0));
                assert_eq!(coefs[1][free_left_var_ind], rat!(0));

                if e == rat!(0) {
                    // lv[0] lv[1] fl fr
                    //    a     b   c  0
                    //    0     f   0  h
                    // a * lv[0] + b * lv[1] + c * fl = 0
                    // lv[0] = b / a * lv[1] + c / a * fl
                    added += self.add_restriction(Restriction::Linear {
                        a: left_vars[1],
                        b: free_left_var,
                        ka: b / a,
                        kb: c / a,
                        c: left_vars[0],
                    }) as usize;

                    // f * lv[1] + h * fr = 0
                    assert_ne!(f, h);

                    continue;
                }
                // Maybe
                assert_ne!(a, e);
                assert_ne!(b, f);
                assert_ne!(a, -e);
                assert_ne!(b, -f);
                assert_ne!(c, rat!(0));
                assert_ne!(h, rat!(0));
                dbg!(a, b, c, e, f, h);

                todo!()
            }

            // if ps == ns {
            //     // ps     pa     pb      na     nb
            //     // 1  | -pka | -pkb |    0 |    0 |
            //     // 0  |    0 |    0 | -nka | -nkb |
            // }

            // if ps == ns {
            //     // pka * pa + pkb * pb = nka * na + nkb * nb
            //     if pa == pb {
            //         // x = pa
            //         // pka * x + pkb * x = nka * na + nkb * nb
            //         // k = (pka + pkb)
            //         // k * x = nka * na + nkb * nb
            //         // x = nka / k * na + nkb / k * nb
            //         let k = pka + pkb;
            //         let new_ka = nka / k;
            //         let new_kb = nkb / k;
            //         added += self.add_restriction(Restriction::Linear {
            //             a: na,
            //             b: nb,
            //             ka: new_ka,
            //             kb: new_kb,
            //             c: pa,
            //         }) as usize;
            //     }
            //     if pa == na {
            //         // pa = x
            //         // pka * x + pkb * pb = nka * x + nkb * nb
            //         // (pka - nka) * x = nkb * nb - pkb * pb
            //         if pka == nka {
            //             // pkb * pb = nkb * nb
            //             assert_eq!(pkb, nkb);
            //             added += self.add_equal(pb, nb)
            //         } else {
            //             let k = pka - nka;
            //             // x = nkb / k * nb - pkb / k * pb
            //             let new_ka = nkb / k;
            //             let new_kb = Rat::MINUS_ONE * pkb / k;
            //             added += self.add_restriction(Restriction::Linear {
            //                 a: nb,
            //                 b: pb,
            //                 ka: new_ka,
            //                 kb: new_kb,
            //                 c: pa,
            //             }) as usize;
            //         }
            //     }
            //     if pa == nb {
            //         // pa = x
            //         // pka * x + pkb * pb = nka * na + nkb * x
            //         let k = pka - nkb;
            //         if k == rat!(0) {
            //             // pkb * pb = nka * na
            //             assert_eq!(pkb, nka);
            //             added += self.add_equal(pb, na);
            //         } else {
            //             added += self.add_restriction(Restriction::Linear {
            //                 a: na,
            //                 b: pb,
            //                 ka: nka / k,
            //                 kb: rat!(-1) * pkb / k,
            //                 c: pa,
            //             }) as usize;
            //         }
            //     }
            //     // pka * pa + pkb * pb = nka * na + nkb * nb
            //     if pb == na {
            //         // pb = x
            //         // pka * pa + pkb * x = nka * x + nkb * nb
            //         assert_eq!(pkb, nka);
            //         // pka * pa  = nkb * nb
            //         assert_eq!(pka, nkb);
            //         added += self.add_equal(pa, nb);
            //     }
            //     // pka * pa + pkb * pb = nka * na + nkb * nb
            //     if pb == nb {
            //         // pb = x
            //         // pka * pa + pkb * x = nka * na + nkb * x
            //         assert_eq!(pkb, nkb);
            //         // pka * pa = nka * na
            //         assert_eq!(pka, nka);
            //         added += self.add_equal(pa, na);
            //     }
            //     // pka * pa + pkb * pb = nka * na + nkb * nb
            //     if na == nb {
            //         // pa = x
            //         // pka * x + pkb * pb = nka * na + nkb * x
            //         assert_eq!(pka, nkb);
            //         // pkb * pb = nka * na
            //         assert_eq!(pkb, nka);
            //         added += self.add_equal(pb, na);
            //     }
            // }
            // // ps = pka * pa + pkb * pb
            // // ns = nka * na + nkb * nb
            // if ps == na {
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if ns == pa {
            //         todo!();
            //         // x = nka * (pka * x + pkb * pb) + nkb * nb
            //     }
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if ns == pb {
            //         todo!();
            //     }
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if ns == nb {
            //         todo!();
            //     }
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if pa == pb {
            //         todo!();
            //     }
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if pa == nb {
            //         todo!();
            //     }
            //     // ns = nka * (pka * pa + pkb * pb) + nkb * nb
            //     if pb == nb {
            //         todo!()
            //     }
            // }
            // // ps = pka * pa + pkb * pb
            // // ns = nka * na + nkb * nb
            // if ps == nb {
            //     // ps = x
            //     // ns = nka * na + nkb * (pka * pa + pkb * pb)
            //     if ns == na {
            //         todo!()
            //     }
            //     if ns == pa {
            //         todo!()
            //     }
            //     if ns == pb {
            //         todo!()
            //     }
            //     if na == pa {
            //         todo!()
            //     }
            //     if na == pb {
            //         todo!()
            //     }
            //     if pa == pb {
            //         todo!()
            //     }
            // }
            // // ps = pka * pa + pkb * pb
            // // ns = nka * na + nkb * nb
            // if pa == ns {
            //     // pa = x
            //     // ps = pka * (nka * na + nkb * nb) + pkb * pb
            //     if ps == na {
            //         todo!()
            //     }
            //     if ps == nb {
            //         todo!()
            //     }
            //     if ps == pb {
            //         todo!()
            //     }
            //     if na == nb {
            //         todo!()
            //     }
            //     if na == pb {
            //         todo!()
            //     }
            //     if nb == pb {
            //         todo!()
            //     }
            // }
            // // ps = pka * pa + pkb * pb
            // // ns = nka * na + nkb * nb
            // if pa == na {
            //     // pa = x
            //     // ps = pka * x + pkb * pb
            //     // ns = nka * x + nkb * nb
            //     // ps - ns = (pka - nka) * x + (pkb - nkb) * pb
            //     if ps == ns {
            //         // (nka - pka) * x = (pkb - nkb) * pb
            //         assert_eq!(nka - pka, pkb - nkb);
            //         added += self.add_equal(pa, pb);
            //     } else if pka == nka {
            //         // ps - ns = (pkb - nkb) * pb
            //         assert_eq!(pkb, nkb);
            //         added += self.add_equal(ps, ns);
            //     } else {
            //         todo!();
            //     }
            // }
            // if pa == nb {
            //     // pa = x
            //     // ps = pka * x + pkb * pb
            //     // ns = nkb * x + nka * na
            //     // ps - ns = (pka - nkb) * x + (pkb - nka) * pb
            //     if ps == ns {
            //         // 0 = (pka - nkb) * x + (pkb - nka) * pb
            //         assert_eq!(pka - nkb, pkb - nka);
            //         added += self.add_equal(pa, pb);
            //     } else if pka == nkb {
            //         // ps - ns = (pkb - nka) * pb
            //         assert_eq!(pkb, nka);
            //         added += self.add_equal(ps, ns);
            //     } else {
            //         todo!();
            //     }
            // }
            // if pb == ns {
            //     // pb = x
            //     // ps = pka * pa + pkb * (nka * na + nkb * nb)
            //     if ps == pa {
            //         todo!()
            //     }
            //     if ps == na {
            //         todo!()
            //     }
            //     if ps == nb {
            //         todo!()
            //     }
            //     if pa == na {
            //         todo!()
            //     }
            //     if pa == nb {
            //         todo!()
            //     }
            //     if na == nb {
            //         todo!()
            //     }
            //     // Introduce 3 variable sum
            // }

            // if pb == na {
            //     // pb = x
            //     // ps = pka * pa + pkb * x
            //     // ns = nka * x + nkb * nb
            //     if pa == nb {
            //         // pa = y
            //         // ps = pkb * x + pka * y
            //         // ns = nka * x + nkb * y
            //         // ps - ns = (pkb - nka) * x + (pka - nkb) * y
            //         assert_eq!(pkb, nka);
            //         // ps - ns = (pka - nkb) * y
            //         assert_eq!(pka, nkb);
            //         added += self.add_equal(ps, ns)
            //     } else if ps == ns {
            //         // ps = y
            //         // y = pka * pa + pkb * x
            //         // y = nka * x + nkb * nb
            //         // pka * pa + pkb * x == nka * x + nkb * nb
            //         assert_eq!(pkb, nka);
            //         // pka * pa == nkb * nb
            //         assert_eq!(pka, nkb);
            //         added += self.add_equal(pa, nb);
            //     } else {
            //         // TODO: Handle case
            //         // dbg!(ps, pkb, pka, pa, ns, nka, nkb, nb);
            //         // todo!();
            //         // assert_ne!(pa, nb)
            //     }
            // }

            // if pb == nb {
            //     // pb = x
            //     // ps = pka * pa + pkb * x
            //     // ns = nka * na + nkb * x
            // }
        }

        added
    }

    fn infer_relations(&mut self) -> usize {
        let mut added = 0;

        // added += self.infer_between_relations();

        let distances = self
            .restrictions
            .iter()
            .copied()
            .filter_map(|x| match x {
                Restriction::Difference { a, b, a_minus_b } => Some((a, b, a_minus_b)),
                _ => None,
            })
            .collect_vec();

        for [(pa, pb, pa_minus_b), (na, nb, na_minus_b)] in
            distances.iter().copied().array_combinations()
        {
            if pa == na {
                added += self.add_symmetric_from(nb, pb, pa_minus_b - na_minus_b);
            }
            if pa == nb {
                added += self.add_symmetric_from(na, pb, pa_minus_b + na_minus_b);
            }
            if pb == na {
                added += self.add_symmetric_from(pa, nb, na_minus_b + pa_minus_b);
            }
            if pb == nb {
                added += self.add_symmetric_from(pa, na, pa_minus_b - na_minus_b);
            }
        }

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
        self.add_restriction(Restriction::Difference { a, b, a_minus_b })
    }

    fn add_restriction(&mut self, r: Restriction) -> bool {
        if self.restrictions.contains(&r) {
            return false;
        }
        self.restrictions.push(r);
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
                let new_resriction = Restriction::Linear {
                    c: node_id,
                    a: a_id,
                    b: b_id,
                    ka: rat!(1, 2u128),
                    kb: rat!(1, 2u128),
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
    Linear {
        a: NodeIndex,
        b: NodeIndex,
        ka: Rat,
        kb: Rat,
        c: NodeIndex,
    },
}

impl Restriction {
    fn related_nodes(self) -> impl Iterator<Item = NodeIndex> {
        match self {
            Restriction::Difference { a, b, .. } => Either::Right([a, b].into_iter()),
            Restriction::Linear { c, a, b, .. } => Either::Left([a, b, c].into_iter()),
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
                Self::Linear {
                    c: l_c,
                    a: l_a,
                    b: l_b,
                    ka: l_ka,
                    kb: l_kb,
                },
                Self::Linear {
                    c: r_c,
                    a: r_a,
                    b: r_b,
                    ka: r_ka,
                    kb: r_kb,
                },
            ) => [
                (l_c, l_ka, l_a, l_kb, l_b) == (r_c, r_ka, r_a, r_kb, r_b),
                (l_c, l_ka, l_a, l_kb, l_b) == (r_c, r_kb, r_b, r_ka, r_a),
                (l_c, *l_ka, l_a, *l_kb, l_b)
                    == (r_a, r_ka.reverse(), r_c, (*r_kb * rat!(-1) / *r_ka), r_b),
                (l_c, *l_ka, l_a, *l_kb, l_b)
                    == (r_a, (*r_kb * rat!(-1) / *r_ka), r_b, r_ka.reverse(), r_c),
                (l_c, *l_ka, l_a, *l_kb, l_b)
                    == (r_b, r_kb.reverse(), r_c, (*r_ka * rat!(-1) / *r_kb), r_a),
                (l_c, *l_ka, l_a, *l_kb, l_b)
                    == (r_b, (*r_ka * rat!(-1) / *r_kb), r_a, r_kb.reverse(), r_c),
            ]
            .contains(&true),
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
