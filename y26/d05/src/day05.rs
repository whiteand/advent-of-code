use std::collections::VecDeque;

use advent_utils::{algo::CollectDecDigits, winnow};
use rustc_hash::FxHashSet;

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

fn parse_buttons(input: &mut &str) -> winnow::Result<Vec<Button>> {
    use Button::*;
    use winnow::Parser;
    use winnow::ascii::{dec_uint, multispace1};
    use winnow::combinator::{alt, delimited, preceded, separated, separated_pair};

    let parse_replace = separated_pair(dec_uint, "->", dec_uint).map(|(a, b)| Replace(a, b));
    let parse_append = dec_uint.map(Append);
    let parse_mul = preceded('*', dec_uint.map(Mul));
    let perse_div = preceded('/', dec_uint.map(Div));
    let parse_oct = "oct".map(|_| Oct);
    let parse_bksp = "bksp".map(|_| Bksp);

    let parse_button_content = alt((
        parse_replace,
        parse_append,
        parse_mul,
        perse_div,
        parse_oct,
        parse_bksp,
    ));

    let parse_button = delimited('[', parse_button_content, ']');

    separated(1.., parse_button, multispace1).parse_next(input)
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
                value /= 8;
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
    let mut visited: FxHashSet<usize> = FxHashSet::default();
    let mut to_visit = VecDeque::with_capacity(32768);
    to_visit.push_back((0usize, 0));
    let mut sum = 0;
    while let Some((v, made_steps)) = to_visit.pop_front() {
        if visited.contains(&v) {
            continue;
        }
        visited.insert(v);
        sum += v;
        if made_steps >= 3 {
            continue;
        }
        for &btn in &buttons {
            let new_value = apply_limited(btn, v);
            to_visit.push_back((new_value, made_steps + 1));
        }
    }
    sum
}
#[tracing::instrument(skip(file_content))]
pub fn part2(mut file_content: &str) -> usize {
    let buttons = parse_buttons(&mut file_content).unwrap();
    let mut visited: FxHashSet<usize> = FxHashSet::default();
    let mut to_visit = VecDeque::with_capacity(32768);
    to_visit.push_back(0usize);
    let mut sum = 0;
    while let Some(v) = to_visit.pop_front() {
        if visited.contains(&v) {
            continue;
        }
        visited.insert(v);
        sum += v;
        to_visit.extend(buttons.iter().copied().map(|btn| apply_limited(btn, v)));
    }
    sum
}

#[cfg(test)]
mod tests {

    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");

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
    #[case::example(EXAMPLE, "35332647")]
    #[case::actual(ACTUAL, "40914088")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
