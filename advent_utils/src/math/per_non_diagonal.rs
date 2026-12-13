use glam::IVec2;

use crate::grid::{NonDiagonal, NonDiagonalDirection};

#[derive(Clone, Copy)]
pub struct PerNonDiagonalDirection<T> {
    pub up: T,
    pub right: T,
    pub left: T,
    pub down: T,
}

impl<T> std::fmt::Debug for PerNonDiagonalDirection<T>
where
    T: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{u: {:?}, r: {:?}, d: {:?},  l: {:?}}}",
            self.up, self.right, self.down, self.left
        )
    }
}

impl<T> PerNonDiagonalDirection<T> {
    pub fn from_fn(f: impl FnMut(IVec2) -> T) -> Self {
        let [up, right, down, left] = Self::dirs().map(f);
        Self {
            up,
            right,
            left,
            down,
        }
    }
    pub fn splat(v: &T) -> Self
    where
        T: Clone,
    {
        Self::from_fn(|_| v.clone())
    }
    pub fn get(&self, dir: IVec2) -> Option<&T> {
        match (dir.x, dir.y) {
            (0, 1) => Some(&self.down),
            (0, -1) => Some(&self.up),
            (1, 0) => Some(&self.right),
            (-1, 0) => Some(&self.left),
            _ => None,
        }
    }
    pub fn get_copy(&self, dir: IVec2) -> Option<T>
    where
        T: Copy,
    {
        self.get(dir).copied()
    }
    /// # Safety
    /// dir should be a unit vector in one of four directions: X, NEG_X, Y, NEG_Y
    pub unsafe fn unsafe_get(&self, dir: IVec2) -> &T {
        match (dir.x, dir.y) {
            (0, 1) => &self.down,
            (0, -1) => &self.up,
            (1, 0) => &self.right,
            (-1, 0) => &self.left,
            _ => unreachable!(),
        }
    }
    pub fn get_mut(&mut self, dir: IVec2) -> Option<&mut T> {
        match (dir.x, dir.y) {
            (0, 1) => Some(&mut self.down),
            (0, -1) => Some(&mut self.up),
            (1, 0) => Some(&mut self.right),
            (-1, 0) => Some(&mut self.left),
            _ => None,
        }
    }
    /// # Safety
    /// dir should be a unit vector in one of four directions: X, NEG_X, Y, NEG_Y
    pub unsafe fn unsafe_get_mut(&mut self, dir: IVec2) -> &mut T {
        match (dir.x, dir.y) {
            (0, 1) => &mut self.down,
            (0, -1) => &mut self.up,
            (1, 0) => &mut self.right,
            (-1, 0) => &mut self.left,
            _ => unreachable!(),
        }
    }

    pub fn all(&self) -> [(IVec2, &T); 4] {
        [
            (IVec2::NEG_Y, &self.up),
            (IVec2::X, &self.right),
            (IVec2::Y, &self.down),
            (IVec2::NEG_X, &self.left),
        ]
    }

    pub fn all_copy(&self) -> [(IVec2, T); 4]
    where
        T: Copy,
    {
        self.all().map(|x| (x.0, *x.1))
    }

    pub fn all_mut(&mut self) -> [(IVec2, &mut T); 4] {
        [
            (IVec2::NEG_Y, &mut self.up),
            (IVec2::X, &mut self.right),
            (IVec2::Y, &mut self.down),
            (IVec2::NEG_X, &mut self.left),
        ]
    }

    pub fn dirs() -> [IVec2; 4] {
        NonDiagonal::directions()
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct PerNonDiagonalDirectionCombinations<T> {
    pub up_up: T,
    pub up_right: T,
    pub up_down: T,
    pub left_up: T,
    pub right_right: T,
    pub down_right: T,
    pub left_right: T,
    pub down_down: T,
    pub left_down: T,
    pub left_left: T,
}

impl<T> std::fmt::Debug for PerNonDiagonalDirectionCombinations<T>
where
    T: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for (i, ((s, e), v)) in self.all().into_iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{s:?}{e:?}: {v:?}")?;
        }
        write!(f, "]")
    }
}

macro_rules! impl_per_non_diagonal_combination {
    ($(($d1:ident,$d2:ident,$field:ident)),*$(,)?) => {
        impl<T> PerNonDiagonalDirectionCombinations<T> {
            pub fn from_fn(mut f: impl FnMut(NonDiagonalDirection, NonDiagonalDirection) -> T) -> Self {
                Self {
                    $($field: f(NonDiagonalDirection::$d1, NonDiagonalDirection::$d2),)*
                }
            }

            pub fn get(&self, a: NonDiagonalDirection, b: NonDiagonalDirection) -> &T {
                match (a, b) {

                    $(
                        #[allow(unused)]
                        (NonDiagonalDirection::$d1, NonDiagonalDirection::$d2) | (NonDiagonalDirection::$d2, NonDiagonalDirection::$d1) => &self.$field,
                    )*
                }
            }

            pub fn get_copy(&self, a: NonDiagonalDirection, b: NonDiagonalDirection) -> T where T: Copy {
                match (a, b) {

                    $(
                        #[allow(unused)]
                        (NonDiagonalDirection::$d1, NonDiagonalDirection::$d2) | (NonDiagonalDirection::$d2, NonDiagonalDirection::$d1) => self.$field,
                    )*
                }
            }

            pub fn get_mut(&mut self, a: NonDiagonalDirection, b: NonDiagonalDirection) -> &mut T {
                match (a, b) {
                    $(
                        #[allow(unused)]
                        (NonDiagonalDirection::$d1, NonDiagonalDirection::$d2) | (NonDiagonalDirection::$d2, NonDiagonalDirection::$d1) => &mut self.$field,
                    )*
                }
            }

            pub fn all(&self) -> [((NonDiagonalDirection, NonDiagonalDirection), &T); 10] {
                [
                    $(((NonDiagonalDirection::$d1, NonDiagonalDirection::$d2), &self.$field),)*
                ]
            }
            pub fn all_mut(&mut self) -> [((NonDiagonalDirection, NonDiagonalDirection), &mut T); 10] {
                [
                    $(((NonDiagonalDirection::$d1, NonDiagonalDirection::$d2), &mut self.$field),)*
                ]
            }

            pub fn all_copied(& self) -> [((NonDiagonalDirection, NonDiagonalDirection), T); 10] where T: Copy {
                [
                    $(((NonDiagonalDirection::$d1, NonDiagonalDirection::$d2), self.$field),)*
                ]
            }
        }
    }
}

impl_per_non_diagonal_combination!(
    (Up, Up, up_up),
    (Up, Right, up_right),
    (Up, Down, up_down),
    (Left, Up, left_up),
    (Right, Right, right_right),
    (Down, Right, down_right),
    (Left, Right, left_right),
    (Down, Down, down_down),
    (Left, Down, left_down),
    (Left, Left, left_left),
);
