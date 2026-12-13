use advent_utils::{
    glam::{self, IVec2},
    grid::{Grid, NonDiagonalDirection},
};
use derive_more::Constructor;
use itertools::Itertools;
use rustc_hash::FxHashMap;

use crate::room::{Room, RoomId};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Constructor)]
pub struct Port {
    pub side: NonDiagonalDirection,
    pub index: usize,
}

impl Port {
    fn offset_index(&self, offset: glam::USizeVec2) -> Self {
        Self {
            side: self.side,
            index: match self.side {
                NonDiagonalDirection::Up | NonDiagonalDirection::Down => offset.x + self.index,
                NonDiagonalDirection::Left | NonDiagonalDirection::Right => offset.y + self.index,
            },
        }
    }
}

impl std::cmp::PartialOrd for Port {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for Port {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.side
            .cmp(&other.side)
            .then_with(|| self.index.cmp(&other.index))
    }
}

impl std::fmt::Debug for Port {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}{}", self.side, self.index)
    }
}

pub struct Chip {
    id: RoomId,
    connections: FxHashMap<(Port, Port), usize>,
    level: usize,
}

impl Chip {
    pub fn iter_side_ports(&self, side: NonDiagonalDirection) -> impl Iterator<Item = Port> {
        self.connections
            .keys()
            .flat_map(|(p1, p2)| [*p1, *p2])
            .filter(move |x| x.side == side)
            .unique()
    }

    pub fn has_port(&self, port: Port) -> bool {
        self.connections
            .keys()
            .flat_map(|(p1, p2)| [*p1, *p2])
            .contains(&port)
    }

    pub fn iter_connections(&self) -> impl Iterator<Item = ((Port, Port), usize)> {
        self.connections.iter().map(|((a, b), c)| ((*a, *b), *c))
    }

    pub fn iter_connected_ports(&self, port: Port) -> impl Iterator<Item = (Port, usize)> {
        self.connections.iter().filter_map(move |((p1, p2), c)| {
            let c = *c;
            let connected_port = if *p1 == port {
                *p2
            } else if *p2 == port {
                *p1
            } else {
                return None;
            };

            Some((connected_port, c))
        })
    }

    pub fn from_mundane(id: RoomId, grid: &Grid<bool>) -> Chip {
        let ports: FxHashMap<IVec2, Port> = itertools::chain!(
            grid.row(0)
                .unwrap()
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, is_wall)| !is_wall)
                .map(|(x, _)| (
                    IVec2::new(x as i32, 0),
                    Port::new(NonDiagonalDirection::Up, x)
                )),
            grid.iter_col_copied((grid.size().x - 1) as usize)
                .enumerate()
                .filter(|(_, is_wall)| !is_wall)
                .map(|(y, _)| (
                    IVec2::new(grid.size().x - 1, y as i32),
                    Port::new(NonDiagonalDirection::Right, y)
                )),
            grid.row((grid.size().y - 1) as usize)
                .unwrap()
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, is_wall)| !is_wall)
                .map(|(x, _)| (
                    IVec2::new(x as i32, grid.size().y - 1),
                    Port::new(NonDiagonalDirection::Down, x)
                )),
            grid.iter_col_copied(0)
                .enumerate()
                .filter(|(_, is_wall)| !is_wall)
                .map(|(y, _)| (
                    IVec2::new(0, y as i32),
                    Port::new(NonDiagonalDirection::Left, y)
                )),
        )
        .collect();

        let mut connections = FxHashMap::default();

        for (&pos, &port) in ports.iter() {
            for reachable_item in pathfinding::prelude::dijkstra_reach(&pos, |prev_pos| {
                let prev_pos = *prev_pos;
                grid.neighbours_copy(prev_pos, NonDiagonalDirection::all().map(|x| x.as_ivec2()))
                    .filter_map(move |(new_pos, is_wall)| (!is_wall).then_some((new_pos, 1)))
            })
            .skip(1)
            {
                let Some(&another_port) = ports.get(&reachable_item.node) else {
                    continue;
                };

                let cost = reachable_item.total_cost;

                let key = if port < another_port {
                    (port, another_port)
                } else {
                    (another_port, port)
                };

                connections.insert(key, cost);
            }
        }

        Chip {
            connections,
            level: 0,
            id,
        }
    }

    pub fn from_chips(
        rooms: &FxHashMap<RoomId, Room>,
        previous_layer: &FxHashMap<RoomId, Chip>,
        chip_id: RoomId,
    ) -> Chip {
        let level = previous_layer.iter().next().map(|x| x.1.level + 1).unwrap();

        let chip_room = rooms.get(&chip_id).unwrap();
        let room_size = rooms
            .iter()
            .next()
            .map(|x| x.1.mundane.size().as_usizevec2())
            .unwrap();

        let chips_grid = chip_room.recursive.map(|id, pos| {
            let offset = room_size * pos.as_usizevec2();

            previous_layer.get(id).unwrap().rename_ports(offset)
        });

        let mut outside_ports: Vec<(IVec2, Port)> = Vec::new();

        for (x, up_chip) in chips_grid.row(0).unwrap().iter().enumerate() {
            let pos = IVec2::new(x as i32, 0);
            for port in up_chip.iter_side_ports(NonDiagonalDirection::Up) {
                outside_ports.push((pos, port))
            }
        }

        for (y, right_chip) in chips_grid.iter_last_col().enumerate() {
            let pos = IVec2::new((chips_grid.cols(0) - 1) as i32, y as i32);
            for port in right_chip.iter_side_ports(NonDiagonalDirection::Right) {
                outside_ports.push((pos, port))
            }
        }
        for (x, down_chip) in chips_grid.last_row().unwrap().iter().enumerate() {
            let pos = IVec2::new(x as i32, (chips_grid.rows_len() - 1) as i32);
            for port in down_chip.iter_side_ports(NonDiagonalDirection::Down) {
                outside_ports.push((pos, port))
            }
        }
        for (y, left_chip) in chips_grid.iter_col(0).enumerate() {
            let y = y as i32;
            let pos = IVec2::new(0, y);

            for port in left_chip.iter_side_ports(NonDiagonalDirection::Left) {
                outside_ports.push((pos, port))
            }
        }

        let mut connections = FxHashMap::<(Port, Port), usize>::default();

        for &(pos, input_outside_port) in outside_ports.iter() {
            let start = (pos, input_outside_port, true);
            for reachable_item in pathfinding::prelude::dijkstra_reach(
                &start,
                |&(prev_pos, prev_port, looking_inside)| {
                    if looking_inside {
                        let chip = chips_grid.get(prev_pos).unwrap();
                        itertools::Either::Left(
                            chip.iter_connected_ports(prev_port)
                                .map(move |(next_port, cost)| ((prev_pos, next_port, false), cost)),
                        )
                    } else {
                        let next_pos = prev_port.side.as_ivec2() + prev_pos;
                        let expected_port = Port::new(prev_port.side.opposite(), prev_port.index);
                        itertools::Either::Right(
                            chips_grid
                                .get(next_pos)
                                .filter(|chip| chip.has_port(expected_port))
                                .map(|_| ((next_pos, expected_port, true), 1usize))
                                .into_iter(),
                        )
                    }
                },
            )
            .skip(1)
            .filter(|item| !item.node.2)
            {
                let (reachable_pos, reachable_port, _) = reachable_item.node;

                if !outside_ports.iter().any(|&(outside_pos, outside_port)| {
                    reachable_pos == outside_pos && reachable_port == outside_port
                }) {
                    continue;
                }
                let cost = reachable_item.total_cost;

                let key = if input_outside_port < reachable_port {
                    (input_outside_port, reachable_port)
                } else {
                    (reachable_port, input_outside_port)
                };

                connections.insert(key, cost);
            }
        }

        Self {
            connections,
            id: chip_id,
            level,
        }
    }

    fn rename_ports(&self, offset: glam::USizeVec2) -> Self {
        Self {
            id: self.id,
            connections: self
                .connections
                .iter()
                .map(|((p1, p2), cost)| {
                    let new_p1 = p1.offset_index(offset);
                    let new_p2 = p2.offset_index(offset);
                    ((new_p1, new_p2), *cost)
                })
                .collect(),
            level: self.level,
        }
    }
}
impl std::fmt::Debug for Chip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{ id: {:?}, level: {:?} connections: [",
            self.id, self.level
        )?;
        for (i, ((a, b), v)) in self.connections.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{:?}->{:?}={:?}", a, b, v)?;
        }
        write!(f, "] }}")
    }
}
