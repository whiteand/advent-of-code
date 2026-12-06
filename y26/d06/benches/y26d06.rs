use divan::black_box;
use y26d06::prolog::parse_prolog;

fn main() {
    divan::main();
}

#[divan::bench]
fn part1() {
    let (_, _, input) = parse_prolog(include_str!("../input.txt"));
    y26d06::part1(black_box(&input));
}

#[divan::bench]
fn part2() {
    let (known, expected_id, input) = parse_prolog(include_str!("../input.txt"));

    y26d06::part2(black_box(&input), known, expected_id);
}
