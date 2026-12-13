use std::{ops::Bound, sync::Arc};

use advent_utils::{
    ascii_enum,
    glam::I64Vec2,
    winnow::{self, ascii::newline},
};
use itertools::Itertools;
use winnow::Parser;

type TInt = i64;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct Linear(I64Vec2);
impl Linear {
    fn new(a: TInt, b: TInt) -> Self {
        Self(I64Vec2::new(a, b))
    }
}
impl std::fmt::Debug for Linear {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.x == -1 {
            write!(f, "{} - acc", self.0.y)
        } else if self.0.x == 1 {
            write!(f, "acc + {}", self.0.y)
        } else {
            unreachable!()
        }
    }
}

impl Linear {
    fn get(self, value: TInt) -> TInt {
        self.0.x * value + self.0.y
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Condition {
    ranges: Vec<RangeCondition>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct RangeCondition([Option<TInt>; 2]);

impl std::fmt::Debug for RangeCondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            [None, None] => write!(f, "-∞..∞"),
            [None, Some(b)] => write!(f, "-∞..{b}"),
            [Some(a), None] => write!(f, "{a}..∞"),
            [Some(a), Some(b)] => write!(f, "{a}..{b}"),
        }
    }
}

impl RangeCondition {
    const ALL: Self = Self([None; 2]);

    const fn below(limit: TInt) -> Self {
        Self([None, Some(limit)])
    }

    const fn above(limit: TInt) -> Self {
        Self([Some(limit), None])
    }

    const fn between(a: TInt, b: TInt) -> Self {
        Self([Some(a), Some(b)])
    }

    fn as_bounds(&self) -> [Bound<TInt>; 2] {
        let mut res = [Bound::Unbounded; 2];

        if let Some(x) = self.0[0] {
            res[0] = Bound::Included(x);
        }
        if let Some(y) = self.0[1] {
            res[1] = Bound::Excluded(y)
        }

        res
    }

    fn or(self, another: Self) -> Option<Self> {
        if self.is_empty() {
            return Some(another);
        }
        if another.is_empty() {
            return Some(self);
        }
        match (self.0[0], self.0[1], another.0[0], another.0[1]) {
            (None, None, _, _) | (_, _, None, None) => Some(Self::ALL),
            (None, Some(b), None, Some(d)) => Some(Self::below(b.max(d))),
            (Some(a), None, Some(c), None) => Some(Self::above(a.min(c))),
            (None, Some(a), Some(b), None) | (Some(b), None, None, Some(a)) => {
                if a >= b {
                    Some(Self::ALL)
                } else {
                    None
                }
            }
            (Some(a), Some(b), Some(c), Some(d)) => {
                if b < c || d < a {
                    None
                } else {
                    Some(Self::between(a.min(c), b.max(d)))
                }
            }
            (None, Some(b), Some(c), Some(d)) | (Some(c), Some(d), None, Some(b)) => {
                if b < c {
                    None
                } else {
                    Some(Self([None, Some(b.max(d))]))
                }
            }
            (Some(a), Some(b), Some(c), None) | (Some(c), None, Some(a), Some(b)) => {
                if b < c {
                    None
                } else {
                    Some(Self::above(a.min(c)))
                }
            }
        }
    }

    fn includes(&self, value: TInt) -> bool {
        self.0[0].is_none_or(|min| value >= min) && self.0[1].is_none_or(|max| value < max)
    }

    fn starts_after(&self, value: TInt) -> bool {
        self.0[0].is_some_and(|x| x > value)
    }

    fn is_empty(&self) -> bool {
        match self.0 {
            [Some(a), Some(b)] => a >= b,
            _ => false,
        }
    }

    fn len(&self) -> Option<usize> {
        match self.0 {
            [None, None] => None,
            [None, Some(_)] => None,
            [Some(_), None] => None,
            [Some(a), Some(b)] => Some(if a < b { (b - a) as usize } else { 0 }),
        }
    }

    fn if_input_transformed_with(&self, dst: Linear) -> RangeCondition {
        match dst.0.x {
            1 => RangeCondition(self.0.map(|x| x.map(|x| x - dst.0.y))),
            -1 => {
                let new_a = self.0[1].map(|b| dst.0.y - b + 1);
                let new_b = self.0[0].map(|a| dst.0.y - a + 1);

                RangeCondition([new_a, new_b])
            }
            _ => unreachable!(),
        }
    }
}

impl std::cmp::PartialOrd for RangeCondition {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Ord for RangeCondition {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;

        match (self.0[0], other.0[0]) {
            (Some(_), None) => Greater,
            (None, Some(_)) => Less,
            (Some(a), Some(b)) => a.cmp(&b),
            (None, None) => match (self.0[1], other.0[1]) {
                (Some(_), None) => Less,
                (None, Some(_)) => Greater,
                (Some(a), Some(b)) => a.cmp(&b),
                (None, None) => Equal,
            },
        }
    }
}

impl From<RangeCondition> for Condition {
    fn from(value: RangeCondition) -> Self {
        Self {
            ranges: vec![value],
        }
    }
}

impl Condition {
    fn new_false() -> Self {
        Self::new(vec![])
    }

    fn new_true() -> Self {
        Self::from(RangeCondition::ALL)
    }

    fn new(ranges: Vec<RangeCondition>) -> Self {
        if !ranges.is_sorted() {
            for [a, b] in ranges.iter().copied().array_windows::<2>() {
                if a <= b {
                    continue;
                }
                panic!("Not sorted: {ranges:?}. a={a:?}, b={b:?}");
            }
        }
        assert!(ranges.is_sorted());
        assert!(ranges.iter().all(|x| !x.is_empty()));
        Self { ranges }
    }

    fn or(&self, another: Arc<Self>) -> Arc<Self> {
        if self.is_trivially_true() {
            return Arc::new(Self::new_true());
        }
        if another.is_trivially_true() {
            return Arc::new(Self::new_true());
        }

        let mut res: Vec<RangeCondition> = Vec::with_capacity(self.ranges.len());

        let mut left_it = self.ranges.iter().copied();
        let mut right_it = another.ranges.iter().copied();
        let mut left_element = left_it.next();
        let mut right_element = right_it.next();

        loop {
            let min_next = match (left_element, right_element) {
                (Some(a), Some(b)) => {
                    if a < b {
                        left_element = left_it.next();
                        Some(a)
                    } else {
                        right_element = right_it.next();
                        Some(b)
                    }
                }
                (Some(a), None) => {
                    left_element = left_it.next();
                    Some(a)
                }
                (None, Some(b)) => {
                    right_element = right_it.next();
                    Some(b)
                }
                (None, None) => None,
            };

            let Some(min_next) = min_next else {
                break;
            };

            let Some(last) = res.pop() else {
                res.push(min_next);
                continue;
            };
            assert!(last <= min_next);

            if let Some(combined) = last.or(min_next) {
                res.push(combined);
            } else {
                res.push(last);
                res.push(min_next);
            }
        }

        Arc::new(Self::new(res))
    }

    fn is_trivially_false(&self) -> bool {
        assert!(self.ranges.iter().all(|x| !x.is_empty()));
        self.ranges.is_empty()
    }

    fn and(&self, another: Arc<Self>) -> Arc<Self> {
        if another.is_trivially_false() {
            return Arc::new(Self::new_false());
        }
        if self.is_trivially_false() {
            return Arc::new(Self::new_false());
        }
        if self.is_trivially_true() {
            return another;
        }
        if another.is_trivially_true() {
            return Arc::new(self.clone());
        }
        self.not().or(another.not()).not()
    }

    fn is_trivially_true(&self) -> bool {
        self.ranges.iter().any(|x| x == &RangeCondition::ALL)
    }

    fn not(&self) -> Arc<Self> {
        if self.is_trivially_false() {
            return Arc::new(Self::new_true());
        }
        if let [a] = self.ranges.as_slice()
            && a == &RangeCondition::ALL
        {
            return Arc::new(Self::new_false());
        }

        let mut res = Vec::new();

        for [a, b] in itertools::chain!(
            std::iter::once(Bound::Unbounded),
            self.ranges.iter().flat_map(|x| x.as_bounds()),
            std::iter::once(Bound::Unbounded),
        )
        .array_windows::<2>()
        .step_by(2)
        .filter(|[a, b]| a != b)
        {
            let left: Option<TInt> = match a {
                Bound::Included(_) => todo!(),
                Bound::Excluded(a) => Some(a),
                Bound::Unbounded => None,
            };
            let right: Option<TInt> = match b {
                Bound::Included(a) => Some(a),
                Bound::Excluded(_) => todo!(),
                Bound::Unbounded => None,
            };
            let range = RangeCondition([left, right]);
            assert!(!range.is_empty());
            res.push(range);
        }

        Arc::new(Self::new(res))
    }
    fn is_true(&self, value: TInt) -> bool {
        self.ranges
            .iter()
            .take_while(|x| !x.starts_after(value))
            .any(|x| x.includes(value))
    }
    fn if_input_transformed_with(&self, dst: Linear) -> Arc<Self> {
        let mut new_ranges: Vec<RangeCondition> = self
            .ranges
            .iter()
            .copied()
            .map(|r| r.if_input_transformed_with(dst))
            .collect();

        if dst.0.x == -1 {
            new_ranges.reverse();
        }
        Arc::new(Self::new(new_ranges))
    }
}

impl std::fmt::Debug for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.ranges.is_empty() {
            return write!(f, "∅");
        }
        for (i, r) in self.ranges.iter().copied().enumerate() {
            if i > 0 {
                write!(f, " | ")?;
            }
            write!(f, "{r:?}")?;
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq)]
struct Instruction {
    expr: Linear,
    condition: Condition,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Cpu {
    acc: TInt,
    ip: usize,
}

ascii_enum! {
    enum TickResult {
        Finished = b'F',
        Ignored = b'I',
        Executed = b'E',
    }
}

impl Cpu {
    fn new(acc: TInt) -> Self {
        Self { acc, ip: 0 }
    }
    fn start<'t>(&'t mut self, program: &'t [Instruction], ip: usize) -> Process<'t> {
        self.ip = ip;
        Process { cpu: self, program }
    }
    fn tick(&mut self, program: &[Instruction]) -> TickResult {
        let Some(instruction) = program.get(self.ip) else {
            return TickResult::Finished;
        };
        if instruction.condition.is_true(self.acc) {
            let value = instruction.expr.get(self.acc);
            self.acc = value;
            self.ip += 1;
            TickResult::Executed
        } else {
            self.ip += 1;
            TickResult::Ignored
        }
    }
}

struct Process<'t> {
    cpu: &'t mut Cpu,
    program: &'t [Instruction],
}

impl Process<'_> {
    fn tick(&mut self) -> TickResult {
        self.cpu.tick(self.program)
    }
}

impl std::fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = {:?} if {:?}", self.expr, self.condition)
    }
}

fn parse_expr(input: &mut &str) -> winnow::Result<Linear> {
    use winnow::ascii::dec_int;
    use winnow::combinator::alt;
    use winnow::combinator::preceded;
    use winnow::combinator::terminated;

    winnow::combinator::trace(
        "parse_expr",
        alt((
            preceded("acc + ", dec_int).map(|x: TInt| Linear::new(1, x)),
            terminated(dec_int, " - acc").map(|x: TInt| Linear::new(-1, x)),
        )),
    )
    .parse_next(input)
}

fn parse_instruction(input: &mut &str) -> winnow::Result<Instruction> {
    use winnow::combinator::alt;
    use winnow::combinator::preceded;
    use winnow::combinator::separated_pair;
    use winnow::prelude::*;

    let parse_condition = parse_condition.map(Condition::from);

    winnow::combinator::trace(
        "parse_instruction",
        alt((
            preceded(
                "acc = ",
                separated_pair(parse_expr, " if ", parse_condition),
            )
            .map(|(expr, condition)| Instruction { expr, condition }),
            preceded("acc = ", parse_expr).map(|expr| Instruction {
                expr,
                condition: RangeCondition::ALL.into(),
            }),
        )),
    )
    .parse_next(input)
}
fn parse_condition(input: &mut &str) -> winnow::Result<RangeCondition> {
    use winnow::ascii::dec_int;
    use winnow::combinator::alt;
    use winnow::combinator::preceded;

    winnow::combinator::trace(
        "parse_condition",
        preceded(
            "acc ",
            alt((
                preceded("> ", dec_int).map(|x: TInt| RangeCondition::above(x + 1)),
                preceded("< ", dec_int).map(|x: TInt| RangeCondition::below(x)),
            )),
        ),
    )
    .parse_next(input)
}
fn parse_instructions(mut input: &str) -> winnow::Result<Vec<Instruction>> {
    use winnow::prelude::*;

    let mut parse_instructions = winnow::combinator::separated(1.., parse_instruction, newline);

    parse_instructions.parse_next(&mut input)
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> TInt {
    let instructions = parse_instructions(file_content).unwrap();
    let mut cpu = Cpu::new(2026);
    let mut process = cpu.start(&instructions, 0);
    loop {
        match process.tick() {
            TickResult::Finished => {
                break;
            }
            _ => continue,
        }
    }
    cpu.acc
}

fn infer_precondition(condition: &Condition, instruction: &Instruction) -> Arc<Condition> {
    condition.and(instruction.condition.not()).or(condition
        .if_input_transformed_with(instruction.expr)
        .and(Arc::new(instruction.condition.clone())))
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let program = parse_instructions(file_content).unwrap();
    let mut condition = Arc::new(Condition::from(RangeCondition([Some(2026), Some(2027)])));

    for instruction in program.into_iter().rev() {
        condition = infer_precondition(&condition, &instruction)
    }

    condition.ranges.iter().map(|x| x.len().unwrap()).sum()
}

#[cfg(test)]
mod tests {
    use crate::day11::{Condition, infer_precondition, parse_condition, parse_instruction};

    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");

    #[rstest]
    #[case("acc > 5", "acc = acc + 1", "5..∞")]
    #[case("acc > 5", "acc = acc + 1 if acc > 5", "6..∞")]
    #[case("acc > 1", "acc = acc + 3 if acc < 0", "-1..0 | 2..∞")]
    fn test_condition_updated(
        #[case] mut condition_str: &str,
        #[case] mut instruction_str: &str,
        #[case] expected_condition_string: &str,
    ) {
        let range = parse_condition(&mut condition_str).unwrap();
        let instruction = parse_instruction(&mut instruction_str).unwrap();
        let condition = Condition::from(range);
        let actual_condition = infer_precondition(&condition, &instruction);
        assert_eq!(format!("{:?}", actual_condition), expected_condition_string,)
    }

    #[rstest]
    #[case::example(EXAMPLE, "3545")]
    #[case::actual(ACTUAL, "52441359")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "40")]
    #[case::actual(ACTUAL, "157223181032294")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
