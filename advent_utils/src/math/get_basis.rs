use glam::IVec3;
use itertools::Itertools;

use crate::math::imat3::IMat3;

pub struct Basis<const K: usize> {
    pub origin: usize,
    pub points: [usize; K],
}

// finds a combination of 4 points which are not placed on the same plane
pub fn get_basis_vec3(vectors: &[IVec3]) -> impl Iterator<Item = Basis<3>> + '_ {
    vectors
        .iter()
        .enumerate()
        .array_combinations::<4>()
        .flat_map(|[(ai, a), (bi, b), (ci, c), (di, d)]| {
            let dx = b - a;
            let dy = c - a;
            let dz = d - a;

            if IMat3::from_axis(dx, dy, dz).determinant() == 0 {
                return None;
            }

            Some(Basis {
                origin: ai,
                points: [bi, ci, di],
            })
        })
}
