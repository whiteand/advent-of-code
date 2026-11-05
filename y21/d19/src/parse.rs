use crate::model::State;

use super::model::Scanner;
use advent_utils::{
    glam::{I64Vec3, IVec3},
    winnow::{self, prelude::*},
};

fn parse_ivec3(input: &mut &str) -> winnow::Result<I64Vec3> {
    (
        winnow::ascii::dec_int,
        ',',
        winnow::ascii::dec_int,
        ',',
        winnow::ascii::dec_int,
    )
        .map(|(x, _, y, _, z)| I64Vec3::new(x, y, z))
        .parse_next(input)
}

fn parse_scanner(input: &mut &str) -> winnow::Result<Scanner> {
    (
        winnow::combinator::delimited("--- scanner ", winnow::ascii::dec_uint, " ---"),
        winnow::ascii::line_ending,
        winnow::combinator::separated(1.., parse_ivec3, winnow::ascii::line_ending),
    )
        .map(|(id, _, measurements)| Scanner::new(id, measurements))
        .parse_next(input)
}

pub fn parse_state(input: &mut &str) -> winnow::Result<State> {
    winnow::combinator::separated(
        1..,
        parse_scanner,
        (winnow::ascii::line_ending, winnow::ascii::line_ending),
    )
    .map(|x: Vec<_>| x.into_iter().collect())
    .parse_next(input)
}
