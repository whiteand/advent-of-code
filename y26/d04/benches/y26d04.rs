use divan::black_box;

fn main() {
    divan::main();
}

#[divan::bench(sample_count = 16000)]
fn part1() {
    let input = include_str!("../input.txt");
    y26d04::part1(black_box(input));
}

#[divan::bench(sample_count = 16000)]
fn part2() {
    let input = include_str!("../input.txt");
    y26d04::part2(black_box(input));
}
