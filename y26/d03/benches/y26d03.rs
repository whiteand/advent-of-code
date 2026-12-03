use divan::black_box;

fn main() {
    divan::main();
}

#[divan::bench(sample_count = 1000)]
fn part1() {
    let input = include_str!("../input.txt");
    y26d03::part1(black_box(input));
}

#[divan::bench(sample_count = 1000)]
fn part2() {
    let input = include_str!("../input.txt");
    y26d03::part2(black_box(input));
}
