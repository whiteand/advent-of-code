use rustc_hash::{FxHashMap, FxHashSet};

use advent_utils::{glam::I64Vec3, math::int_mat3::IntMat3};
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
    real_points: FxHashSet<I64Vec3>,
    real_points_array: Vec<I64Vec3>,
    real_point_indexes_by_distance: FxHashMap<i64, Vec<[usize; 2]>>,
    scanner_orientations: Vec<Option<Orientation>>,
}

impl State {
    pub fn scanner_ids(&self) -> impl Iterator<Item = ScannerId> + '_ {
        self.scanners.iter().map(|x| x.id)
    }
    pub fn real_points(&self) -> &FxHashSet<I64Vec3> {
        &self.real_points
    }

    pub fn add_real_points(&mut self, points: impl IntoIterator<Item = I64Vec3>) {
        for p in points {
            if self.real_points.insert(p) {
                let j = self.real_points_array.len();
                for (i, pp) in self.real_points_array.iter().enumerate() {
                    let d = p.distance_squared(*pp);
                    self.real_point_indexes_by_distance
                        .entry(d)
                        .or_default()
                        .push([i, j]);
                }
                self.real_points_array.push(p);
            }
        }
    }

    pub fn get_reals_for_views(&self, views: [I64Vec3; 4]) -> impl Iterator<Item = [I64Vec3; 4]> {
        let reals = self.real_points_array.as_slice();
        let indexes_by_length = &self.real_point_indexes_by_distance;

        let dab = views[0].distance_squared(views[1]);
        let dac = views[0].distance_squared(views[2]);
        let dad = views[0].distance_squared(views[3]);
        let dbc = views[1].distance_squared(views[2]);
        let dbd = views[1].distance_squared(views[3]);
        let dcd = views[2].distance_squared(views[3]);

        indexes_by_length
            .get(&dab)
            .into_iter()
            .flat_map(move |x| x.iter())
            .copied()
            .flat_map(move |[ai, bi]| [[ai, bi], [bi, ai]])
            .flat_map(move |[ai, bi]| {
                let b = reals[bi];
                indexes_by_length
                    .get(&dac)
                    .into_iter()
                    .flat_map(move |x| x.iter())
                    .copied()
                    .flat_map(move |p| {
                        if p[0] == ai {
                            Some(p[1])
                        } else if p[1] == ai {
                            Some(p[0])
                        } else {
                            None
                        }
                    })
                    .filter(move |&ci| {
                        let c = reals[ci];
                        c.distance_squared(b) == dbc
                    })
                    .map(move |ci| [ai, bi, ci])
            })
            .flat_map(move |[ai, bi, ci]| {
                let b = reals[bi];
                let c = reals[ci];

                indexes_by_length
                    .get(&dad)
                    .into_iter()
                    .flat_map(move |x| x.iter())
                    .copied()
                    .flat_map(move |p| {
                        if p[0] == ai {
                            Some(p[1])
                        } else if p[1] == ai {
                            Some(p[0])
                        } else {
                            None
                        }
                    })
                    .filter(move |&di| {
                        let d = reals[di];
                        d.distance_squared(b) == dbd && d.distance_squared(c) == dcd
                    })
                    .map(move |di| [ai, bi, ci, di].map(|i| reals[i]))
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
            real_point_indexes_by_distance: Default::default(),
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

#[cfg(test)]
mod tests {
    use advent_utils::{glam::I64Vec3, math::int_mat3::IntMat3};

    use crate::model::Orientation;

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
