use advent_utils::{
    algo::CollectDecDigits,
    winnow::{self, Parser},
};

#[derive(Copy, PartialEq, Clone, Eq)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl std::fmt::Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(arg0) => write!(f, "[{arg0}]"),
            Self::Mul(arg0) => write!(f, "[*{arg0}]"),
            Self::Div(arg0) => write!(f, "[/{arg0}]"),
            Self::Replace(arg0, arg1) => write!(f, "[{arg0}->{arg1}]"),
            Self::Oct => write!(f, "[oct]"),
            Self::Bksp => write!(f, "[bksp]"),
        }
    }
}

fn parse_button(input: &mut &str) -> winnow::Result<Button> {
    winnow::combinator::delimited(
        '[',
        winnow::combinator::alt((
            winnow::combinator::separated_pair(
                winnow::ascii::dec_uint,
                "->",
                winnow::ascii::dec_uint,
            )
            .map(|(a, b)| Button::Replace(a, b)),
            winnow::ascii::dec_uint.map(|d| Button::Append(d)),
            winnow::combinator::preceded('*', winnow::ascii::dec_uint.map(|d| Button::Mul(d))),
            winnow::combinator::preceded('/', winnow::ascii::dec_uint.map(|d| Button::Div(d))),
            "oct".map(|_| Button::Oct),
            "bksp".map(|_| Button::Bksp),
        )),
        ']',
    )
    .parse_next(input)
}

fn parse_buttons(input: &mut &str) -> winnow::Result<Vec<Button>> {
    winnow::combinator::separated(1.., parse_button, winnow::ascii::multispace1).parse_next(input)
}

fn apply(btn: Button, mut value: usize) -> usize {
    match btn {
        Button::Append(a) => value * 10 + a,
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(a, b) => {
            if value == 0 {
                return if a == 0 { b as usize } else { 0 };
            }
            let mut digits: Vec<u8> = Vec::new();
            while value > 0 {
                let d = (value % 10) as u8;
                digits.push(if d == a { b } else { d });
                value /= 10;
            }
            assert!(!digits.is_empty());
            digits.reverse();
            digits.into_iter().collect_dec_digits().unwrap()
        }
        Button::Oct => {
            if value == 0 {
                return 0;
            }
            let mut res: Vec<u8> = Vec::new();
            while value > 0 {
                let d = (value % 8) as u8;
                value = value / 8;
                res.push(d);
            }
            res.reverse();
            res.into_iter().collect_dec_digits::<usize>().unwrap()
        }
        Button::Bksp => value / 10,
    }
}

fn apply_limited(btn: Button, value: usize) -> usize {
    let res = apply(btn, value);
    if res > 9999 { value } else { res }
}

#[tracing::instrument(skip(file_content))]
pub fn part1(mut file_content: &str) -> usize {
    let buttons = parse_buttons(&mut file_content).unwrap();
    pathfinding::directed::dijkstra::dijkstra_reach(&0usize, |&a| {
        let mut res = Vec::<(usize, usize)>::new();
        for button in &buttons {
            res.push((apply(*button, a), 1));
        }
        res
    })
    .take_while(|x| x.total_cost <= 3)
    .map(|x| x.node)
    .sum()
}
#[tracing::instrument(skip(file_content))]
pub fn part2(mut file_content: &str) -> usize {
    let buttons = parse_buttons(&mut file_content).unwrap();
    pathfinding::directed::dijkstra::dijkstra_reach(&0usize, |&a| {
        let mut res = Vec::<(usize, usize)>::new();
        for button in &buttons {
            res.push((apply_limited(*button, a), 1));
        }
        res
    })
    .map(|x| x.node)
    .sum()
}

#[cfg(test)]
mod tests {
    use crate::day05::{apply, parse_button};

    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");

    #[rstest]
    #[case("[3]", 0, 3)]
    #[case("[3]", 3, 33)]
    #[case("[*11]", 0, 0)]
    #[case("[*11]", 123, 1353)]
    #[case("[/7]", 118, 16)]
    #[case("[/7]", 16, 2)]
    #[case("[1->8]", 101, 808)]
    #[case("[0->8]", 0, 8)]
    #[case("[oct]", 123, 173)]
    #[case("[oct]", 173, 255)]
    #[case("[bksp]", 26, 2)]
    #[case("[bksp]", 2, 0)]
    fn test_buttons(#[case] mut button_str: &str, #[case] input: usize, #[case] expected: usize) {
        // println!("{button_str} {input}");
        let button = parse_button(&mut button_str).unwrap();
        let value = apply(button, input);
        assert_eq!(value, expected);
    }

    #[rstest]
    #[case::example(EXAMPLE, "4268")]
    #[case::actual(ACTUAL, "23444")]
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
