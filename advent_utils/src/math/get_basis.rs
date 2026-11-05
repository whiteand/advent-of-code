use glam::{I64Vec3, IVec3};
use itertools::Itertools;

use crate::math::int_mat3::IntMat3;

pub struct Basis<const K: usize> {
    pub indexes: [usize; K],
}

// finds a combination of 4 points which are not placed on the same plane
pub fn get_basis_vec3(vectors: &[I64Vec3]) -> impl Iterator<Item = Basis<4>> + '_ {
    vectors
        .iter()
        .enumerate()
        .array_combinations::<4>()
        .flat_map(|[(ai, a), (bi, b), (ci, c), (di, d)]| {
            let dx = b - a;
            let dy = c - a;
            let dz = d - a;

            if IntMat3::<i64>::from_axis(dx, dy, dz).determinant() == 0 {
                return None;
            }

            Some(Basis {
                indexes: [ai, bi, ci, di],
            })
        })
}
