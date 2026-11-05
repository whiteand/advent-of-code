use std::{
    collections::{BTreeMap, HashMap, HashSet},
    mem::ManuallyDrop,
};

use advent_utils::{
    glam::I64Vec3,
    math::{get_basis::get_basis_vec3, int_mat3::IntMat3},
};
use itertools::Itertools;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ScannerId(pub usize);

impl std::fmt::Debug for ScannerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub struct Scanner {
    pub id: ScannerId,
    pub views: Vec<I64Vec3>,
}

#[derive(Debug)]
pub struct State {
    scanners: Vec<Scanner>,
    real_points: HashSet<I64Vec3>,
    real_points_array: Vec<I64Vec3>,
    scanner_orientations: Vec<Option<Orientation>>,
}

impl State {
    pub fn scanner_ids(&self) -> impl Iterator<Item = ScannerId> + '_ {
        self.scanners.iter().map(|x| x.id)
    }
    pub fn real_points(&self) -> &HashSet<I64Vec3> {
        &self.real_points
    }

    pub fn add_real_points(&mut self, points: impl IntoIterator<Item = I64Vec3>) {
        for p in points {
            if self.real_points.insert(p) {
                self.real_points_array.push(p);
            }
        }
    }

    pub fn get_reals_for_views(&self, views: [I64Vec3; 4]) -> impl Iterator<Item = [I64Vec3; 4]> {
        let reals = self.real_points_array.as_slice();

        let n = reals.len();

        let distances = [
            views[0].distance_squared(views[1]),
            views[0].distance_squared(views[2]),
            views[0].distance_squared(views[3]),
            views[1].distance_squared(views[2]),
            views[1].distance_squared(views[3]),
            views[2].distance_squared(views[3]),
        ];

        (0..n).into_iter().flat_map(move |ai| {
            let a = reals[ai];
            (0..n)
                .filter(move |bi| *bi != ai && reals[*bi].distance_squared(a) == distances[0])
                .map(move |i| ((ai, a), (i, reals[i])))
                .flat_map(move |((ai, a), (bi, b))| {
                    (0..n)
                        .filter(move |ci| {
                            *ci != ai
                                && *ci != bi
                                && reals[*ci].distance_squared(a) == distances[1]
                                && reals[*ci].distance_squared(b) == distances[3]
                        })
                        .map(move |i| ((ai, a), (bi, b), (i, reals[i])))
                        .flat_map(move |((ai, a), (bi, b), (ci, c))| {
                            (0..n)
                                .filter(move |di| {
                                    *di != ai
                                        && *di != bi
                                        && *di != ci
                                        && reals[*di].distance_squared(a) == distances[2]
                                        && reals[*di].distance_squared(b) == distances[4]
                                        && reals[*di].distance_squared(c) == distances[5]
                                })
                                .map(move |di| [a, b, c, reals[di]])
                        })
                })
        })
    }

    pub fn get_orientation(&self, scanner_id: ScannerId) -> Option<Orientation> {
        self.scanner_orientations
            .get(scanner_id.0)
            .copied()
            .flatten()
    }

    pub fn get_views(&self, scanner_id: ScannerId) -> &[I64Vec3] {
        &self.scanners[scanner_id.0].views
    }

    pub fn set_orientation(&mut self, scanner_id: ScannerId, orientation: Orientation) {
        assert!(self.scanner_orientations[scanner_id.0].is_none());
        self.scanner_orientations[scanner_id.0] = Some(orientation);
    }
}

impl FromIterator<Scanner> for State {
    fn from_iter<T: IntoIterator<Item = Scanner>>(iter: T) -> Self {
        let scanners: Vec<_> = iter.into_iter().collect();

        assert!(scanners.iter().enumerate().all(|(ind, s)| s.id.0 == ind));

        Self {
            scanner_orientations: (0..scanners.len()).map(|_| None).collect(),
            scanners,
            real_points_array: Default::default(),
            real_points: Default::default(),
        }
    }
}

impl Scanner {
    pub fn new(id: usize, views: Vec<I64Vec3>) -> Self {
        Self {
            id: ScannerId(id),
            views,
        }
    }

    pub fn distances(&self) -> ScannerDistances {
        let mut distances_squared: Vec<_> = self
            .views
            .iter()
            .copied()
            .enumerate()
            .array_combinations::<2>()
            .map(|[(i, a), (j, b)]| (i, j, a.distance_squared(b)))
            .collect();

        distances_squared.sort_by_key(|x| x.2);

        ScannerDistances {
            id: self.id,
            distances_squared: distances_squared,
        }
    }
}

impl std::fmt::Debug for Scanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]:", self.id.0)?;
        for m in &self.views {
            write!(f, " <{},{},{}>", m.x, m.y, m.z)?;
        }
        Ok(())
    }
}

pub struct ScannerDistances {
    pub id: ScannerId,
    distances_squared: Vec<(usize, usize, i64)>,
}

#[derive(Clone, Debug)]
pub struct MatchingDistances {
    pub scanner_ids: [ScannerId; 2],
    pub matches: [Vec<[usize; 2]>; 2],
}

#[derive(Copy, Clone)]
pub struct Alias {
    pub indexes: [usize; 2],
    pub count: usize,
}

impl std::fmt::Debug for Alias {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}->{}(n=${})",
            self.indexes[0], self.indexes[1], self.count
        )
    }
}
pub struct Aliases {
    pub scanner_ids: [ScannerId; 2],
    pub aliases: Vec<Alias>,
}

impl std::fmt::Debug for Aliases {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{:?}->{:?}] {:?}",
            self.scanner_ids[0], self.scanner_ids[1], self.aliases
        )
    }
}

impl MatchingDistances {
    pub fn matches(&self) -> impl Iterator<Item = [[usize; 2]; 2]> + '_ {
        self.matches[0]
            .iter()
            .copied()
            .zip(self.matches[1].iter().copied())
            .map(|(a, b)| [a, b])
    }

    pub fn get_aliases(&self) -> Aliases {
        let mut possible_aliases_map = HashMap::<usize, BTreeMap<usize, usize>>::new();
        for [a, b] in
            self.matches()
                .flat_map(|[[left_start, left_end], [right_start, right_end]]| {
                    [
                        [left_start, right_end],
                        [left_start, right_start],
                        [left_end, right_end],
                        [left_end, right_start],
                    ]
                })
        {
            *possible_aliases_map
                .entry(a)
                .or_default()
                .entry(b)
                .or_default() += 1;
        }

        let mut aliases = Vec::new();

        while let Some(most_sure_alias) = possible_aliases_map
            .keys()
            .copied()
            .flat_map(|left| {
                possible_aliases_map
                    .get(&left)
                    .unwrap()
                    .iter()
                    .max_by_key(|e| e.1)
                    .map(|(right, n)| Alias {
                        indexes: [left, *right],
                        count: *n,
                    })
            })
            .max_by_key(|x| x.count)
        {
            aliases.push(most_sure_alias);

            possible_aliases_map.remove(&most_sure_alias.indexes[0]);

            let mut entries_to_remove = Vec::new();

            for x in possible_aliases_map.iter_mut() {
                x.1.remove(&most_sure_alias.indexes[1]);
                if x.1.is_empty() {
                    entries_to_remove.push(*x.0);
                }
            }
            for e in entries_to_remove.into_iter() {
                possible_aliases_map.remove(&e);
            }
        }

        Aliases {
            aliases,
            scanner_ids: self.scanner_ids,
        }
    }
}

impl ScannerDistances {
    pub fn get_same_distances(&self, another: &Self) -> MatchingDistances {
        let mut left_it = self.distances_squared.iter().copied();
        let mut right_it = another.distances_squared.iter().copied();
        let mut matching_distances = MatchingDistances {
            matches: [Vec::new(), Vec::new()],
            scanner_ids: [self.id, another.id],
        };

        let Some(mut last_left) = left_it.next() else {
            return matching_distances;
        };
        let Some(mut last_right) = right_it.next() else {
            return matching_distances;
        };

        loop {
            if last_left.2 == last_right.2 {
                matching_distances.matches[0].push([last_left.0, last_left.1]);
                matching_distances.matches[1].push([last_right.0, last_right.1]);

                let Some(new_last_left) = left_it.next() else {
                    return matching_distances;
                };
                last_left = new_last_left;
                let Some(new_last_right) = right_it.next() else {
                    return matching_distances;
                };
                last_right = new_last_right;
                continue;
            }
            if last_left.2 > last_right.2 {
                let Some(new_last_right) = right_it.next() else {
                    return matching_distances;
                };
                last_right = new_last_right;
                continue;
            } else {
                let Some(new_last_left) = left_it.next() else {
                    return matching_distances;
                };
                last_left.2 = new_last_left.2;
            }
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Orientation {
    pub origin: I64Vec3,
    pub rotation: IntMat3<i64>,
}

impl Orientation {
    pub fn new(origin: I64Vec3, rotation: IntMat3<i64>) -> Self {
        Self { origin, rotation }
    }

    pub fn real_to_view(&self, real: I64Vec3) -> I64Vec3 {
        self.rotation.mul_vec3(real - self.origin)
    }

    pub fn view_to_real(&self, view: I64Vec3) -> I64Vec3 {
        self.rotation.inverse().unwrap().mul_vec3(view) + self.origin
    }

    pub fn identity() -> Self {
        Self {
            origin: I64Vec3::ZERO,
            rotation: IntMat3::<i64>::identity(),
        }
    }

    pub fn infer(real: [I64Vec3; 4], view: [I64Vec3; 4]) -> Option<Self> {
        for [(ai, a), (bi, b)] in real.iter().copied().enumerate().array_combinations::<2>() {
            let ab_sq = a.distance_squared(b);
            let c = view[ai];
            let d = view[bi];
            let cd_sq = c.distance_squared(d);
            if cd_sq != ab_sq {
                return None;
            }
        }

        let all_rotations = [
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::Y, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::Y, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::NEG_Y, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::NEG_Y, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::Z, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::Z, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::NEG_Z, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::X, I64Vec3::NEG_Z, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::Y, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::Y, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::NEG_Y, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::NEG_Y, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::Z, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::Z, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::NEG_Z, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::NEG_Z, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::X, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::X, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::NEG_X, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::NEG_X, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::Z, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::Z, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::NEG_Z, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::Y, I64Vec3::NEG_Z, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::X, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::X, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::NEG_X, I64Vec3::Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::NEG_X, I64Vec3::NEG_Z),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::Z, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::Z, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::NEG_Z, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Y, I64Vec3::NEG_Z, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::X, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::X, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::NEG_X, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::NEG_X, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::Y, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::Y, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::NEG_Y, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::Z, I64Vec3::NEG_Y, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::X, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::X, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::NEG_X, I64Vec3::Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::NEG_X, I64Vec3::NEG_Y),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::Y, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::Y, I64Vec3::NEG_X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::NEG_Y, I64Vec3::X),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_Z, I64Vec3::NEG_Y, I64Vec3::NEG_X),
        ];

        let (diff, rotation) = all_rotations
            .iter()
            .copied()
            .flat_map(|r| {
                let projected = real.map(|v| r.mul_vec3(v));
                let uniqs = projected
                    .iter()
                    .zip_eq(view)
                    .map(|(a, b)| a - b)
                    .unique()
                    .collect_vec();
                (uniqs.len() == 1).then_some((uniqs[0], r))
            })
            .next()?;

        let orientation = all_rotations
            .iter()
            .flat_map(|r| {
                let rotated_origin = r.mul_vec3(diff);
                let possible_orientation = Orientation {
                    origin: rotated_origin,
                    rotation,
                };

                let projected = real.map(|v| possible_orientation.real_to_view(v));
                if projected == view {
                    return Some(possible_orientation);
                }
                None
            })
            .next()?;

        Some(orientation)
    }
}

#[derive(Debug)]
pub struct ScannerPositions {
    entries: Vec<(ScannerId, Orientation)>,
}

impl ScannerPositions {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
    pub fn set_position(&mut self, scanner_id: ScannerId, orientation: Orientation) {
        if let Some(x) = self.get_position_mut(scanner_id) {
            *x = orientation;
        } else {
            self.entries.push((scanner_id, orientation));
        }
    }

    pub fn get_position_mut(&mut self, scanner_id: ScannerId) -> Option<&mut Orientation> {
        self.entries
            .iter_mut()
            .find(|x| x.0 == scanner_id)
            .map(|r| &mut r.1)
    }

    pub fn get_position(&self, scanner_id: ScannerId) -> Option<&Orientation> {
        self.entries
            .iter()
            .find(|x| x.0 == scanner_id)
            .map(|r| &r.1)
    }

    pub fn infer(&mut self, aliases: &Aliases, measurements: [&[I64Vec3]; 2], real_index: usize) {
        let non_real_index = 1 - real_index;
        let real_scanner_id = aliases.scanner_ids[real_index];
        let non_real_scanner_id = aliases.scanner_ids[non_real_index];
        let real_measurements = measurements[real_index];
        let non_real_measurements = measurements[non_real_index];
        let real_orientation = self.get_position(real_scanner_id).unwrap();

        let real = aliases
            .aliases
            .iter()
            .map(|a| real_orientation.view_to_real(real_measurements[a.indexes[real_index]]))
            .collect_vec();
        let views = aliases
            .aliases
            .iter()
            .map(|a| non_real_measurements[a.indexes[non_real_index]])
            .collect_vec();
        for basis in get_basis_vec3(&real) {
            let real_sub: [I64Vec3; 4] = [
                real[basis.indexes[0]],
                real[basis.indexes[1]],
                real[basis.indexes[2]],
                real[basis.indexes[3]],
            ];
            let view_sub: [I64Vec3; 4] = [
                views[basis.indexes[0]],
                views[basis.indexes[1]],
                views[basis.indexes[2]],
                views[basis.indexes[3]],
            ];
            if let Some(orientation) = Orientation::infer(real_sub, view_sub) {
                self.set_position(non_real_scanner_id, orientation);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use advent_utils::{glam::I64Vec3, math::int_mat3::IntMat3};

    use crate::model::Orientation;

    #[test]
    fn test_all_rotations() {
        let options = [["X", "NEG_X"], ["Y", "NEG_Y"], ["Z", "NEG_Z"]];
        let mut res: Vec<String> = Vec::default();
        for ai in 0..3 {
            let a_options = options[ai];
            for aii in 0..2 {
                let a = a_options[aii];
                for bi in 0..3 {
                    if bi == ai {
                        continue;
                    }
                    let b_options = options[bi];
                    for bii in 0..2 {
                        let b = b_options[bii];
                        for ci in 0..3 {
                            if ci == bi || ci == ai {
                                continue;
                            }
                            let c_options = options[ci];
                            for cii in 0..2 {
                                let c = c_options[cii];
                                res.push(format!("IntMat3::<i64>::from_axis(I64Vec3::{a}, I64Vec3::{b}, I64Vec3::{c})"))
                            }
                        }
                    }
                }
            }
        }
        for s in res {
            println!("{s},");
        }
    }

    #[test]
    fn test_orientation() {
        let orig = [
            I64Vec3::new(-618, -824, -621),
            I64Vec3::new(-537, -823, -458),
            I64Vec3::new(-447, -329, 318),
            I64Vec3::new(404, -588, -901),
            I64Vec3::new(544, -627, -890),
            I64Vec3::new(528, -643, 409),
            I64Vec3::new(-661, -816, -575),
            I64Vec3::new(390, -675, -793),
            I64Vec3::new(423, -701, 434),
            I64Vec3::new(-345, -311, 381),
            I64Vec3::new(459, -707, 401),
            I64Vec3::new(-485, -357, 347),
        ];

        let scanner2_orientation = Orientation::new(
            I64Vec3::new(68, -1246, -43),
            IntMat3::<i64>::from_axis(I64Vec3::NEG_X, I64Vec3::Y, I64Vec3::NEG_Z),
        );

        let transformed = orig.map(|v| scanner2_orientation.real_to_view(v));

        let expected = [
            I64Vec3::new(686, 422, 578),
            I64Vec3::new(605, 423, 415),
            I64Vec3::new(515, 917, -361),
            I64Vec3::new(-336, 658, 858),
            I64Vec3::new(-476, 619, 847),
            I64Vec3::new(-460, 603, -452),
            I64Vec3::new(729, 430, 532),
            I64Vec3::new(-322, 571, 750),
            I64Vec3::new(-355, 545, -477),
            I64Vec3::new(413, 935, -424),
            I64Vec3::new(-391, 539, -444),
            I64Vec3::new(553, 889, -390),
        ];

        assert_eq!(transformed, expected,);

        let transformed_back = transformed.map(|v| scanner2_orientation.view_to_real(v));

        assert_eq!(orig, transformed_back)
    }
}
