pub mod algo;
pub mod array_2d;
pub mod ascii_enum;
mod binary_search;
pub mod bitfield;
pub mod disjoint_set;
pub mod doubly_linked_list;
pub mod genetic;
pub mod grid;
pub mod immutable_lists;
pub mod math;
pub mod parse;
pub mod reduces;
mod save_to_png;
pub use save_to_png::save_to_png;
pub mod svg;

pub use array_2d::Array2d;
pub use binary_search::binary_search;
pub use glam;
pub use immutable_lists::*;
pub use rand;
pub use winnow;
pub mod nom {
    pub use nom::*;
    pub fn parse_usize(input: &str) -> nom::IResult<&str, usize> {
        nom::character::complete::u64
            .map(|x| x as usize)
            .parse(input)
    }
    pub fn parse_isize(input: &str) -> nom::IResult<&str, isize> {
        nom::character::complete::i64
            .map(|x| x as isize)
            .parse(input)
    }
}
