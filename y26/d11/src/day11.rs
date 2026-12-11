use std::sync::Arc;

use advent_utils::{
    ascii_enum,
    glam::I64Vec2,
    winnow::{self, ascii::newline},
};

type TInt = i64;
type TVec2 = I64Vec2;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct Linear(I64Vec2);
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
enum Condition {
    True,
    GreaterThanZero(Linear),
    And(Arc<Condition>, Arc<Condition>),
    Or(Arc<Condition>, Arc<Condition>),
    False,
}

impl Condition {
    fn or(&self, another: Arc<Self>) -> Arc<Self> {
        match self {
            Condition::True => Arc::new(Self::True),
            Condition::False => another,
            x => Arc::new(Self::Or(Arc::new(x.clone()), another)),
        }
    }
    fn and(&self, another: Arc<Self>) -> Arc<Self> {
        match self {
            Condition::True => another,
            Condition::False => Arc::new(Self::False),
            x => Arc::new(Self::And(Arc::new(x.clone()), another)),
        }
    }
    fn is_true(&self, value: TInt) -> bool {
        match self {
            Condition::True => true,
            Condition::GreaterThanZero(linear) => linear.get(value) > 0,
            Condition::And(a, b) => a.is_true(value) && b.is_true(value),
            Condition::Or(a, b) => a.is_true(value) || b.is_true(value),
            Condition::False => false,
        }
    }
    fn is_always_true(&self) -> bool {
        matches!(&self, Condition::True)
    }
}

impl std::fmt::Debug for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::True => write!(f, "true"),
            Condition::GreaterThanZero(Linear(linear)) => {
                if linear.x < 0 {
                    write!(f, "acc < {}", linear.y)
                } else {
                    write!(f, "acc > {}", -linear.y)
                }
            }
            Condition::And(a, b) => {
                write!(f, "({:?}) && ({:?}) ", a, b)
            }
            Condition::Or(a, b) => {
                write!(f, "({:?}) || ({:?}) ", a, b)
            }
            Condition::False => write!(f, "false"),
        }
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
    TickResult {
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
        if self.condition.is_always_true() {
            write!(f, "acc = {:?}", self.expr)
        } else {
            write!(f, "acc = {:?} if {:?}", self.expr, self.condition)
        }
    }
}

fn parse_instructions(mut input: &str) -> winnow::Result<Vec<Instruction>> {
    use winnow::ascii::dec_int;
    use winnow::combinator::alt;
    use winnow::combinator::preceded;
    use winnow::combinator::separated_pair;
    use winnow::combinator::terminated;
    use winnow::prelude::*;

    let parse_expr = || {
        winnow::combinator::trace(
            "parse_expr",
            alt((
                preceded("acc + ", dec_int).map(|x: TInt| Linear(TVec2::new(1, x))),
                terminated(dec_int, " - acc").map(|x: TInt| Linear(TVec2::new(-1, x))),
            )),
        )
    };
    let parse_condition = winnow::combinator::trace(
        "parse_condition",
        preceded(
            "acc ",
            alt((
                preceded("> ", dec_int)
                    .map(|x: TInt| Condition::GreaterThanZero(Linear(TVec2::new(1, -x)))),
                preceded("< ", dec_int)
                    .map(|x: TInt| Condition::GreaterThanZero(Linear(TVec2::new(-1, x)))),
            )),
        ),
    );
    let parse_instruction = winnow::combinator::trace(
        "parse_instruction",
        alt((
            preceded(
                "acc = ",
                separated_pair(parse_expr(), " if ", parse_condition),
            )
            .map(|(expr, condition)| Instruction { expr, condition }),
            preceded("acc = ", parse_expr()).map(|expr| Instruction {
                expr,
                condition: Condition::True,
            }),
        )),
    );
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

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    file_content.len()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "0")]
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
