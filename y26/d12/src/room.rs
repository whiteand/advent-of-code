use advent_utils::{
    glam::IVec2,
    grid::{Grid, ToAsciiChar},
    parse,
};
use derive_more::Constructor;
use itertools::Itertools;

#[derive(derive_more::From, PartialEq, Eq, Hash, Copy, Clone)]
pub struct RoomId(#[from] u8);

impl ToAsciiChar for RoomId {
    fn to_ascii_char(&self) -> u8 {
        self.0
    }
}

impl std::fmt::Debug for RoomId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_ascii_char() as char)
    }
}

#[derive(Constructor)]
pub struct Room {
    pub ty: RoomId,
    pub recursive: Grid<RoomId>,
    pub mundane: Grid<bool>,
}

impl Room {
    pub fn get_mundane(&self, pos: IVec2) -> bool {
        self.mundane.get_copy(pos).unwrap_or(true)
    }

    pub fn get_recursive(&self, pos: IVec2) -> Option<RoomId> {
        self.recursive.get_copy(pos)
    }

    pub fn parse_many(input: &str) -> impl Iterator<Item = Self> {
        input
            .split("\n\n\n")
            .map(|room_str| room_str.split("\n\n").collect_array::<3>().unwrap())
            .map(|[a, b, c]| {
                let ty = a
                    .strip_prefix("Room \"")
                    .and_then(|s| s.strip_suffix("\":"))
                    .unwrap()
                    .as_bytes()
                    .as_array::<1>()
                    .unwrap()
                    .first()
                    .copied()
                    .map(RoomId::from)
                    .unwrap();

                let recursive = parse::ascii_grid::<RoomId>(b);
                let mundane = parse::ascii_grid::<u8>(c).map(|x, _| match x {
                    b'#' => true,
                    b'.' => false,
                    _ => unreachable!(),
                });

                Room::new(ty, recursive, mundane)
            })
    }
}
