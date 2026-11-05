use std::ops::{Deref, DerefMut};

use glam::{I16Vec2, I64Vec2, I8Vec2, IVec2};

#[derive(Debug, Copy, Clone)]
pub struct IntMat2<T> {
    elements: [T; 4],
}

impl<T> Deref for IntMat2<T> {
    type Target = [T; 4];

    fn deref(&self) -> &Self::Target {
        &self.elements
    }
}

impl<T> DerefMut for IntMat2<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.elements
    }
}

macro_rules! impl_mat_2 {
    ($(($t:ty, $v2:ty)),*) => {
        $(impl IntMat2<$t> {
            pub const fn zero() -> Self {
                Self { elements: [0; 4] }
            }
            /**
             * Creates a matrix
             * (m1 m2)
             * (m3 m4)
             */
            pub const fn new(elements: [$t; 4]) -> Self  {
                Self { elements: elements }
            }

            pub const fn identity() -> Self {
                Self::new([1, 0, 0, 1])
            }

            pub const fn from_columns(ox: $v2, oy: $v2) -> Self {
                Self::new([ox.x, oy.x, ox.y, oy.y])
            }

            pub fn get_by_coords(&self, i: usize, j: usize) -> $t {
                assert!((0..2).contains(&i));
                assert!((0..2).contains(&j));
                let ind = i * 2 + j;
                self.elements[ind]
            }

            pub fn get_mut_by_coords(&mut self, i: usize, j: usize) -> $t {
                assert!((0..2).contains(&i));
                assert!((0..2).contains(&j));
                let ind = i * 2 + j;
                self.elements[ind]
            }

            pub const fn determinant(&self) -> $t {
                self.elements[0] * self.elements[3] - self.elements[1] * self.elements[2]
            }
        })*
    };
}

impl_mat_2!((i32, IVec2), (i64, I64Vec2), (i16, I16Vec2), (i8, I8Vec2));
