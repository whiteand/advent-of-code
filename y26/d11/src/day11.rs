use advent_utils::{
    glam::IVec2,
    winnow::{self, ascii::newline},
};

type TInt = i32;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct Linear(IVec2);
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

#[derive(Copy, Clone, PartialEq, Eq)]
struct Condition(Option<Linear>);

impl Condition {
    fn is_true(self, value: TInt) -> bool {
        self.0.is_none_or(|x| x.get(value) > 0)
    }
    fn is_always_true(self) -> bool {
        self.0.is_none()
    }
}

impl std::fmt::Debug for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Some(a) => {
                if a.0.x < 0 {
                    write!(f, "acc < {}", a.0.y)
                } else {
                    write!(f, "acc > {}", -a.0.y)
                }
            }
            None => write!(f, "true"),
        }
    }
}

struct Instruction {
    expr: Linear,
    condition: Condition,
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
                preceded("acc + ", dec_int).map(|x: TInt| Linear(IVec2::new(1, x))),
                terminated(dec_int, " - acc").map(|x: TInt| Linear(IVec2::new(-1, x))),
            )),
        )
    };
    let parse_condition = winnow::combinator::trace(
        "parse_condition",
        preceded(
            "acc ",
            alt((
                preceded("> ", dec_int).map(|x: TInt| Condition(Some(Linear(IVec2::new(1, -x))))),
                preceded("< ", dec_int).map(|x: TInt| Condition(Some(Linear(IVec2::new(-1, x))))),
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
                condition: Condition(None),
            }),
        )),
    );
    let mut parse_instructions = winnow::combinator::separated(1.., parse_instruction, newline);

    parse_instructions.parse_next(&mut input)
}

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let instructions = parse_instructions(file_content).unwrap();
    dbg!(&instructions);
    file_content.len()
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
