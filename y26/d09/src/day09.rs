use std::collections::{BinaryHeap, HashMap, HashSet};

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

// #[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let mut grid = ascii_grid(file_content).map(|x, _| Cell::from_repr(*x).unwrap());

    let mut inferred = Transaction::default();
    infer_grid_elements(&mut grid, &mut inferred, |_, _, _| true).unwrap();

    grid_cost(&grid)
}

fn grid_cost(grid: &Grid<Cell>) -> usize {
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
enum SolutionError {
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
    tx: &mut Transaction,
    mut can_place: impl FnMut(&mut Grid<Cell>, IVec2, Cell) -> bool,
) -> Result<usize, SolutionError> {
    let base = tx.len();
    loop {
        let initial_total = tx.len();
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
                return Err(SolutionError::Contradiction);
            }
            if it.len() > 1 {
                continue;
            }

            grid.set(p, it[0]);
            tx.set(p);
        }
        if initial_total == tx.len() {
            break;
        }
    }

    Ok(tx.len() - base)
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
            Self::iter_directed(grid, current, 0).take_while(move |x| x.0 != current),
            Self::iter_directed(grid, current, 1).take_while(move |x| x.0 != current)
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
    damaged_sets_after: GridDisjointSets,
    transition: Transaction,
}

#[derive(Debug)]
struct SolutionThread {
    score: usize,
    previous_decisions_amount: usize,
    cell: Cell,
    position: IVec2,
}

struct Part2 {
    grid: Grid<Cell>,
    transaction: Transaction,
    possible_cells: Vec<Cell>,
    initial_disjoint_sets: GridDisjointSets,
    made_decisions: Vec<Decision>,
    threads: Vec<SolutionThread>,
}

impl Part2 {
    fn new(file_content: &str) -> Self {
        let mut grid = ascii_grid(file_content).map(|x, _| Cell::from_repr(*x).unwrap());
        let mut transaction = Transaction::default();
        infer_grid_elements(&mut grid, &mut transaction, |_, _, _| true).unwrap();
        transaction.clear();
        let mut initial_disjoint_sets = GridDisjointSets::new(grid.size());

        join_wires_into_sets(&grid, &mut initial_disjoint_sets);

        let made_decisions: Vec<Decision> = Vec::new();
        let threads: Vec<SolutionThread> = Vec::new();

        let possible_cells = Vec::new();

        Self {
            made_decisions,
            initial_disjoint_sets,
            threads,
            grid,
            possible_cells,
            transaction,
        }
    }

    fn current_disjoint_sets(&self) -> &GridDisjointSets {
        self.made_decisions
            .last()
            .map(|x| &x.wire_sets_after)
            .unwrap_or(&self.initial_disjoint_sets)
    }

    fn print(&self) {
        print_sets(&self.grid, self.current_disjoint_sets());
    }

    // #[tracing::instrument(skip(self))]
    fn remaining_damaged(&self) -> impl Iterator<Item = (IVec2, Cell)> {
        self.grid
            .entries()
            .filter(|(_, v)| v.is_damaged())
            .map(|x| (x.0, *x.1))
    }

    // #[tracing::instrument(skip(self))]
    fn finished(&self) -> bool {
        self.remaining_damaged().take(1).count() == 0
    }

    // #[tracing::instrument(skip(self))]
    fn get_wire_coordinates(&self) -> impl Iterator<Item = IVec2> {
        let sets = self.current_disjoint_sets();
        let grid = &self.grid;
        sets.iter()
            .map(|x| x.member)
            .map(|member| sets.member_to_vec(member))
            .filter(|pos| grid.get_copy(*pos).unwrap().is_wire())
    }

    // #[tracing::instrument(skip(self))]
    fn get_wire_end(&self, wire_pos: IVec2) -> Option<DetachedWireIter> {
        let grid = &self.grid;
        assert!(grid.get_copy(wire_pos).unwrap().is_wire());
        let mut wire_iter = WireIter::iter_directed(&grid, wire_pos, 0);
        while wire_iter.next().is_some() {
            if wire_iter.current() == wire_pos {
                return None;
            }
        }
        Some(wire_iter.detach())
    }

    // #[tracing::instrument(skip(self))]
    fn find_ways_to_proceed(&mut self) -> Result<(), SolutionError> {
        for wire_pos in self.get_wire_coordinates().collect_vec() {
            let Some(wire_end) = self.get_wire_end(wire_pos) else {
                return Err(SolutionError::Contradiction);
            };

            let wire_end = wire_end.current;

            {
                let possible_cells = &mut self.possible_cells;
                let grid = &self.grid;

                possible_cells.extend(get_possible_candidates(grid, wire_end));
            }

            {
                let wire_sets = self
                    .made_decisions
                    .last()
                    .map(|x| &x.wire_sets_after)
                    .unwrap_or(&self.initial_disjoint_sets);
                let grid = &self.grid;
                self.possible_cells
                    .retain(|x| Self::can_place(grid, wire_end, *x, wire_sets));
            }

            assert!(self.possible_cells.len() > 1);

            // tracing::info!(?wire_end, ?self.possible_cells, "found possible");

            if self.possible_cells.is_empty() {
                return Err(SolutionError::Contradiction);
            }

            let scores = self
                .possible_cells
                .iter()
                .copied()
                .collect_vec()
                .into_iter()
                .map(|x| self.eval(x, wire_end))
                .collect_vec();

            for (i, x) in self.possible_cells.drain(..).enumerate() {
                self.threads.push(SolutionThread {
                    score: scores[i],
                    previous_decisions_amount: self.made_decisions.len(),
                    cell: x,
                    position: wire_end,
                });
            }
        }

        Ok(())
    }

    fn eval(&mut self, cell: Cell, position: IVec2) -> usize {
        match self.make_decision(cell, position) {
            Ok(decision) => {
                let score = self.grid.entries().filter(|(_, v)| !v.is_damaged()).count();
                self.rollback_decision(decision);
                score
            }
            Err(_) => 0,
        }
    }

    // #[tracing::instrument(skip(self, decision))]
    fn rollback_decision(&mut self, decision: Decision) {
        decision.transition.rollback(&mut self.grid);
        // self.print();
    }

    // #[tracing::instrument(skip(self))]
    fn rollback_decisions(&mut self, decisions_to_have: usize) {
        assert!(decisions_to_have <= self.made_decisions.len());
        while self.made_decisions.len() > decisions_to_have {
            let decision = self.made_decisions.pop().unwrap();
            self.rollback_decision(decision);
        }
    }

    // #[tracing::instrument(skip(self))]
    fn pop_thread(&mut self) -> Option<SolutionThread> {
        let last_thread_decisions_amount =
            self.threads.last().map(|x| x.previous_decisions_amount)?;
        let max_thread_index: usize = self
            .threads
            .iter()
            .enumerate()
            .rev()
            .take_while(|(_, x)| x.previous_decisions_amount == last_thread_decisions_amount)
            .max_by_key(|x| x.1.score)
            .map(|x| x.0)?;

        let t = self.threads.remove(max_thread_index);

        self.rollback_decisions(t.previous_decisions_amount);

        Some(t)
    }

    // #[tracing::instrument(skip(self, wires_set, tx))]
    fn set_cell(
        &mut self,
        cell: Cell,
        pos: IVec2,
        wires_set: &mut GridDisjointSets,
        tx: &mut Transaction,
    ) {
        // tracing::info!(?cell, ?pos, "set_cell");
        assert!(cell.is_wire());
        assert!(self.grid.get_copy(pos).is_some_and(|x| x.is_damaged()));

        self.grid.set(pos, cell);
        tx.set(pos);

        if let Some(connected_wires) =
            get_connected_wire_set_members(&self.grid, cell, pos, wires_set)
        {
            assert_ne!(connected_wires[0], connected_wires[1]);
            wires_set.join(connected_wires[0], connected_wires[1]);
        }
    }

    // #[tracing::instrument(skip(self))]
    fn make_decision(&mut self, cell: Cell, position: IVec2) -> Result<Decision, SolutionError> {
        assert!(cell.is_wire());
        assert!(self.grid.get_copy(position).is_some_and(|x| x.is_damaged()));

        let mut tx = Transaction::default();

        let mut wire_sets_after = self.current_disjoint_sets().clone();

        self.set_cell(cell, position, &mut wire_sets_after, &mut tx);

        let grid = &mut self.grid;

        if let Err(e) = infer_grid_elements(grid, &mut tx, |g, p, c| {
            Self::can_place(g, p, c, &wire_sets_after)
        }) {
            tx.rollback(grid);

            return Err(e);
        }

        join_wires_into_sets(grid, &mut wire_sets_after);

        Ok(Decision {
            cell,
            position,
            wire_sets_after,
            transition: tx,
        })
    }

    // #[tracing::instrument(skip(grid, wire_sets))]
    fn can_place(
        grid: &Grid<Cell>,
        position: IVec2,
        cell: Cell,
        wire_sets: &GridDisjointSets,
    ) -> bool {
        for n in NonDiagonal::directions().map(|d| d + position) {
            let Some(cell) = grid.get_copy(n) else {
                continue;
            };
            if cell.is_wire() && get_possible_candidates(grid, n).count() == 0 {
                return false;
            }
        }
        get_connected_wire_set_members(grid, cell, position, wire_sets).is_none_or(|a| a[0] != a[1])
    }
    // #[tracing::instrument(skip(self))]
    fn run_thread(&mut self, thread: SolutionThread) -> Result<(), SolutionError> {
        let decision = self.make_decision(thread.cell, thread.position)?;
        self.made_decisions.push(decision);
        // self.print();

        if !self.finished() {
            self.find_ways_to_proceed()?;
        }

        Ok(())
    }
}

// #[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut controller = Part2::new(file_content);

    let ways_before = controller.threads.len();

    controller.find_ways_to_proceed().unwrap();

    let after_contradiciton_new_cnt = controller.threads.len();

    assert!(after_contradiciton_new_cnt > ways_before);

    let mut i = 0;

    while let Some(thread) = controller.pop_thread() {
        i += 1;
        if i % 5000 == 0 {
            controller.print();
            tracing::info!(len=?controller.threads.len(), decisions=?&controller.made_decisions.len(), "Solving");
            i = 0;
        }
        match controller.run_thread(thread) {
            Ok(_) => {
                // tracing::info!("Proceed thread");
                if controller.finished() {
                    controller.print();
                    break;
                }
            }
            Err(_) => {
                // tracing::warn!("Thread failed");
            }
        }
    }

    grid_cost(&controller.grid)
}

fn get_connected_wire_set_members(
    grid: &Grid<Cell>,
    cell: Cell,
    pos: IVec2,
    wire_sets: &GridDisjointSets,
) -> Option<[usize; 2]> {
    Some(
        cell.connects()
            .unwrap()
            .map(|d| pos + d)
            .into_iter()
            .filter(|d| grid.get(*d).is_some())
            .collect_array::<2>()?
            .map(|p| wire_sets.vec_to_member(p)),
    )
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
        if visited_wire_sets.contains(&set.member) {
            continue;
        }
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
    #[case::example(EXAMPLE, "662985")]
    // #[case::actual(ACTUAL, "0")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
