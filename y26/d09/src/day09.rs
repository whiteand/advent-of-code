use std::collections::{HashMap, HashSet, VecDeque};

use advent_utils::disjoint_set::GridDisjointSets;
use advent_utils::glam::IVec2;
use advent_utils::grid::{NonDiagonal, ToAsciiChar};
use advent_utils::{grid::Grid, parse::ascii_grid};
use colored::Color;
use itertools::Itertools;
use strum::{Display, FromRepr};

#[derive(Copy, Clone, PartialEq, Eq, FromRepr)]
#[repr(u8)]
enum Cell {
    Obstruction = b'#',
    Damaged = b'.',
    Vertical = b'|',
    Horizontal = b'-',
    BottomRight = b'F',
    BottomLeft = b'7',
    TopRight = b'L',
    TopLeft = b'J',
}

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", char::from(*self as u8))
    }
}

impl Cell {
    fn cost(self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::BottomRight => 5,
            Cell::BottomLeft => 7,
            Cell::TopRight => 11,
            Cell::TopLeft => 13,
        }
    }
    fn is_wire(self) -> bool {
        matches!(
            self,
            Cell::Vertical
                | Cell::Horizontal
                | Cell::BottomRight
                | Cell::BottomLeft
                | Cell::TopRight
                | Cell::TopLeft
        )
    }
    fn is_damaged(self) -> bool {
        self == Cell::Damaged
    }
    fn is_obstruction(self) -> bool {
        self == Cell::Obstruction
    }
    fn connects(self) -> Option<[IVec2; 2]> {
        match self {
            Cell::Obstruction => None,
            Cell::Damaged => None,
            Cell::Vertical => Some([IVec2::NEG_Y, IVec2::Y]),
            Cell::Horizontal => Some([IVec2::NEG_X, IVec2::X]),
            Cell::BottomRight => Some([IVec2::Y, IVec2::X]),
            Cell::BottomLeft => Some([IVec2::Y, IVec2::NEG_X]),
            Cell::TopRight => Some([IVec2::NEG_Y, IVec2::X]),
            Cell::TopLeft => Some([IVec2::NEG_Y, IVec2::NEG_X]),
        }
    }
    fn next_pos(self) -> impl Iterator<Item = IVec2> {
        let mut array = [IVec2::ZERO; 4];
        let mut added = 0;

        match self {
            Cell::Obstruction => {}
            Cell::Damaged => {
                array.copy_from_slice(&NonDiagonal::directions());
                added = NonDiagonal::directions().len();
            }
            _ => {
                let connects = self.connects().unwrap();
                array[..connects.len()].copy_from_slice(&connects);
                added = connects.len()
            }
        }

        array.into_iter().take(added)
    }
}

fn other_directions(dirs: [IVec2; 2]) -> [IVec2; 2] {
    let mut res = [IVec2::ZERO; 2];
    let mut added = 0;
    for d in NonDiagonal::directions() {
        if dirs.contains(&d) {
            continue;
        }
        res[added] = d;
        added += 1;
    }
    res
}

fn position_factor(v: IVec2) -> usize {
    (1 + v.y + v.x * 1000) as usize
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let mut grid = ascii_grid(file_content).map(|x, _| Cell::from_repr(*x).unwrap());

    let mut inferred = Transaction::default();
    infer_grid_elements(&mut grid, &mut inferred, |_, _, _| true).unwrap();

    grid.entries_copy()
        .map(|(p, x)| position_factor(p) as usize * x.cost())
        .sum()
}

fn can_place(grid: &Grid<Cell>, pos: IVec2, cell: Cell) -> bool {
    let current = grid.get_copy(pos).unwrap();
    if current != Cell::Damaged && current != cell {
        return false;
    }
    let Some(connects) = cell.connects() else {
        return false;
    };
    let connected_cells = match connects.map(|delta| grid.get(pos + delta)) {
        [Some(Cell::Obstruction) | None, _] => {
            return false;
        }
        [_, Some(Cell::Obstruction) | None] => {
            return false;
        }
        [Some(a), Some(b)] => [a, b],
    };

    let can_connect_to = [0, 1].map(|i| match connected_cells[i] {
        Cell::Obstruction => false,
        Cell::Damaged => true,
        x => x.connects().unwrap().contains(&-connects[i]),
    });
    if !can_connect_to[0] || !can_connect_to[1] {
        return false;
    }
    let not_connects = other_directions(connects);

    let disallowed_by = [0, 1].map(|i| {
        let dir = not_connects[i];
        let cell = grid.get_copy(pos + dir);
        match cell {
            Some(Cell::Damaged) => false,
            Some(Cell::Obstruction) => false,
            Some(x) => x.connects().unwrap().contains(&-dir),
            None => false,
        }
    });

    if disallowed_by[0] || disallowed_by[1] {
        return false;
    }

    true
}
#[derive(Copy, Clone, Display, Debug)]
enum InferError {
    Contradiction,
}

#[derive(Default)]
struct Transaction(Vec<IVec2>);

impl Transaction {
    fn set(&mut self, pos: IVec2) {
        self.0.push(pos);
    }
    fn clear(&mut self) {
        self.0.clear();
    }
    fn rollback(&self, grid: &mut Grid<Cell>) {
        for x in &self.0 {
            grid.set(*x, Cell::Damaged);
        }
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

fn infer_grid_elements(
    grid: &mut Grid<Cell>,
    inferred: &mut Transaction,
    mut can_place: impl FnMut(&mut Grid<Cell>, IVec2, Cell) -> bool,
) -> Result<usize, InferError> {
    let base = inferred.len();
    loop {
        let initial_total = inferred.len();
        let empty_coords = grid
            .entries_copy()
            .filter_map(|(p, x)| match x {
                Cell::Damaged => Some(p),
                _ => None,
            })
            .collect_vec();

        for p in empty_coords {
            let mut it = get_possible_candidates(&grid, p).collect_vec();
            it.retain(|c| can_place(grid, p, *c));

            if it.is_empty() {
                return Err(InferError::Contradiction);
            }
            if it.len() > 1 {
                continue;
            }

            grid.set(p, it[0]);
            inferred.set(p);
        }
        if initial_total == inferred.len() {
            break;
        }
    }

    Ok(inferred.len() - base)
}

fn get_possible_candidates(grid: &Grid<Cell>, p: IVec2) -> impl Iterator<Item = Cell> {
    [
        Cell::TopRight,
        Cell::Vertical,
        Cell::TopLeft,
        Cell::BottomRight,
        Cell::Horizontal,
        Cell::BottomLeft,
    ]
    .into_iter()
    .filter(move |x| can_place(grid, p, *x))
}

impl ToAsciiChar for Cell {
    fn to_ascii_char(&self) -> u8 {
        *self as u8
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct DetachedWireIter {
    current: IVec2,
    previous: IVec2,
}
impl std::fmt::Debug for DetachedWireIter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{},{} -> {},{}",
            self.previous.x, self.previous.y, self.current.x, self.current.y
        )
    }
}

impl DetachedWireIter {
    fn next(&mut self, grid: &Grid<Cell>) -> Option<(IVec2, Cell)> {
        let current_wire_cell = grid.get_copy(self.current).filter(|x| x.is_wire())?;
        let next_pos = current_wire_cell
            .next_pos()
            .map(|delta| self.current + delta)
            .filter(|x| grid.get(*x).is_some())
            .find(|x| *x != self.previous)?;

        self.move_to(next_pos);

        return Some((next_pos, grid.get_copy(next_pos).expect("cell")));
    }

    fn attach(self, grid: &mut Grid<Cell>) -> WireIter<'_> {
        WireIter {
            grid: grid,
            detached: self,
        }
    }

    fn push(&self, grid: &mut Grid<Cell>, value: Cell) {
        grid.set(self.current, value);
    }

    fn move_to(&mut self, next_pos: IVec2) {
        self.previous = self.current;
        self.current = next_pos;
    }

    fn turn_around(&mut self) {
        std::mem::swap(&mut self.current, &mut self.previous)
    }

    fn current_cell(&self, grid: &Grid<Cell>) -> Cell {
        grid.get_copy(self.current).expect("cell")
    }
}

struct WireIter<'t> {
    grid: &'t Grid<Cell>,
    detached: DetachedWireIter,
}

impl std::fmt::Debug for WireIter<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", &self.detached)
    }
}

impl<'t> WireIter<'t> {
    fn iter_directed(
        grid: &'t Grid<Cell>,
        current: IVec2,
        initial_connection_index: usize,
    ) -> Self {
        let initial_cell = grid.get_copy(current).expect("wire");
        let previous =
            current + initial_cell.connects().expect("wire")[1 - initial_connection_index];

        Self {
            grid,
            detached: DetachedWireIter { current, previous },
        }
    }
    fn iter_all(grid: &'t Grid<Cell>, current: IVec2) -> impl Iterator<Item = (IVec2, Cell)> {
        let current_cell = grid
            .get_copy(current)
            .filter(|x| x.is_wire())
            .expect("wire");

        itertools::chain!(
            std::iter::once((current, current_cell)),
            Self::iter_directed(grid, current, 0),
            Self::iter_directed(grid, current, 1)
        )
    }

    fn detach(self) -> DetachedWireIter {
        self.detached
    }

    fn clone(&self) -> Self {
        Self {
            grid: self.grid,
            detached: self.detached,
        }
    }

    fn current_cell(&self) -> Cell {
        self.detached.current_cell(self.grid)
    }
    fn current(&self) -> IVec2 {
        self.detached.current
    }
}

impl Iterator for WireIter<'_> {
    type Item = (IVec2, Cell);

    fn next(&mut self) -> Option<Self::Item> {
        self.detached.next(self.grid)
    }
}

struct Decision {
    cell: Cell,
    position: IVec2,
    wire_sets_after: GridDisjointSets,
}

struct PotentialDecision {
    previous_decisions_amount: usize,
    cell: Cell,
    position: IVec2,
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut grid = ascii_grid(file_content).map(|x, _| Cell::from_repr(*x).unwrap());

    let mut transaction = Transaction::default();

    infer_grid_elements(&mut grid, &mut transaction, |_, _, _| true).unwrap();

    transaction.clear();

    let mut initial_disjoint_sets = GridDisjointSets::new(grid.size());

    join_wires_into_sets(&grid, &mut initial_disjoint_sets);

    print_sets(&grid, &initial_disjoint_sets);

    let damaged = grid.iter().copied().filter(|x| x.is_damaged()).count();
    tracing::info!(?damaged, "damaged counted");

    let mut made_decisions: Vec<Decision> = Vec::new();
    let mut after_contradiction: Vec<PotentialDecision> = Vec::new();
    let mut current_wire_sets = &initial_disjoint_sets;

    let mut possible_cells = Vec::new();

    loop {
        let damaged_cnt = grid
            .iter()
            .copied()
            .filter(|x| x.is_damaged())
            .take(2)
            .count();
        if damaged_cnt <= 0 {
            break;
        }
        let wire_pos = get_wire_coordinates(&grid, current_wire_sets)
            .next()
            .expect("There is always a wire");
        let wire_end = get_wire_end(&grid, wire_pos);

        assert!(wire_end.current_cell().is_damaged());
        possible_cells.extend(get_possible_candidates(&grid, wire_end.current()));
        assert!(possible_cells.len() > 1);
        tracing::info!(?wire_end, ?possible_cells, "found possible");
        for x in possible_cells.drain(1..) {
            after_contradiction.push(PotentialDecision {
                previous_decisions_amount: made_decisions.len(),
                cell: x,
                position: wire_end.current(),
            });
        }
        assert_eq!(possible_cells.len(), 1);
        let cell_to_place = possible_cells[0];
        let wire_end = wire_end.detach();
        let newly_connected_set_ids =
            get_connected_wire_set_members(cell_to_place, wire_end.current, current_wire_sets);

        let mut new_wire_sets = current_wire_sets.clone();
        wire_end.push(&mut grid, cell_to_place);
        transaction.set(wire_end.current);
        match infer_grid_elements(&mut grid, &mut transaction, |grid, pos, c| {
            print_sets(&grid, current_wire_sets);
            let joined_sets = get_connected_wire_set_members(c, pos, &new_wire_sets);

            joined_sets[0] != joined_sets[1]
        }) {
            Ok(_) => {
                print_sets(&grid, current_wire_sets);
                todo!();
            }
            Err(_) => {
                todo!();
            }
        }
        todo!();
    }

    0
}

fn get_connected_wire_set_members(
    cell: Cell,
    pos: IVec2,
    wire_sets: &GridDisjointSets,
) -> [usize; 2] {
    cell.connects()
        .unwrap()
        .map(|d| pos + d)
        .map(|p| wire_sets.vec_to_member(p));
}

fn get_wire_end(grid: &Grid<Cell>, wire_pos: IVec2) -> WireIter {
    assert!(grid.get_copy(wire_pos).unwrap().is_wire());
    let mut wire_iter = WireIter::iter_directed(&grid, wire_pos, 0);
    while wire_iter.next().is_some() {}
    wire_iter
}

fn get_wire_coordinates(grid: &Grid<Cell>, sets: &GridDisjointSets) -> impl Iterator<Item = IVec2> {
    sets.iter()
        .map(|x| x.member)
        .map(|member| sets.member_to_vec(member))
        .filter(|pos| grid.get_copy(*pos).unwrap().is_wire())
}

fn print_sets(grid: &Grid<Cell>, current_wire_sets: &GridDisjointSets) {
    use colored::Color::*;
    const PALETTE: [Color; 6] = [
        BrightRed,
        BrightGreen,
        BrightYellow,
        BrightBlue,
        BrightMagenta,
        BrightCyan,
    ];

    let mut decided_color: HashMap<usize, colored::Color> = HashMap::new();
    let mut last_color_ind = 0;

    let set_grid = grid.map(|x, p| {
        (
            *x,
            if x.is_wire() {
                let member = current_wire_sets.get_set_by_vec(p).member;
                if let Some(c) = decided_color.get(&member) {
                    *c
                } else {
                    last_color_ind += 1;
                    last_color_ind %= PALETTE.len();
                    decided_color.insert(member, PALETTE[last_color_ind]);
                    PALETTE[last_color_ind]
                }
            } else {
                colored::Color::White
            },
        )
    });

    println!("{}", set_grid.render_colored_ascii());
}

fn join_wires_into_sets(grid: &Grid<Cell>, disjoint_sets: &mut GridDisjointSets) {
    let mut visited_wire_sets: HashSet<usize> = HashSet::default();

    for (p, c) in grid.entries_copy() {
        if !c.is_wire() {
            continue;
        }

        let mut set = disjoint_sets.get_set_of_shortening_path(p);
        for (p, _) in WireIter::iter_all(grid, p) {
            set = disjoint_sets.join(set.member, disjoint_sets.vec_to_member(p))
        }

        visited_wire_sets.insert(set.member);
    }
}

impl From<&Cell> for Color {
    fn from(value: &Cell) -> Self {
        match value {
            Cell::Obstruction => Color::Red,
            Cell::Damaged => Color::TrueColor {
                r: 18,
                g: 18,
                b: 18,
            },
            Cell::Vertical => Color::White,
            Cell::Horizontal => Color::White,
            Cell::BottomRight => Color::White,
            Cell::BottomLeft => Color::White,
            Cell::TopRight => Color::White,
            Cell::TopLeft => Color::White,
        }
    }
}

pub fn print_grid(grid: &Grid<Cell>) {
    use colored::Colorize;
    for r in grid.rows() {
        for c in r {
            let res = format!("{}", c.to_ascii_char());
            print!("{}", res.red());
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "290521")]
    // #[case::actual(ACTUAL, "0")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "0")]
    // #[case::actual(ACTUAL, "0")]
    #[ignore]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
