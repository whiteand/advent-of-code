use divan::black_box;
use y26d06::day06::PART2_KNOWN;

fn main() {
    divan::main();
}

#[divan::bench]
fn part1() {
    let input = include_str!("../input.txt");
    y26d06::part1(black_box(input));
}

#[divan::bench]
fn part2() {
    let input = include_str!("../input.txt");

    y26d06::part2(black_box(input), PART2_KNOWN, 2026);
}
