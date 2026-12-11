use colored::Colorize;
use std::io::Read;
use tracing_subscriber::layer::SubscriberExt;
use y26d11::{part1, part2};

fn read_input() -> String {
    if let Some(x) = std::env::args().nth(1) {
        let file_path = std::env::current_dir().unwrap().join(x);
        std::fs::read_to_string(file_path).unwrap()
    } else {
        let mut input = String::new();
        std::io::stdin().read_to_string(&mut input).unwrap();
        input
    }
}

fn main() {
    // let (chrome_layer, _guard) = tracing_chrome::ChromeLayerBuilder::new().build();
    // tracing_subscriber::util::SubscriberInitExt::init(
    //     tracing_subscriber::layer::SubscriberExt::with(
    //         tracing_subscriber::registry(),
    //         chrome_layer,
    //     ),
    // );
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::FmtSubscriber::builder()
            .without_time()
            .finish()
            .with(tracing_subscriber::EnvFilter::from_default_env()),
    );

    // Read input either from file or stdin
    let input = read_input();

    let mut instant = std::time::Instant::now();

    let result = part1(&input);
    let duration = instant.elapsed();
    println!(
        "Part 1: {} {}",
        result,
        if result == 52441359 {
            "OK".green()
        } else {
            "ERROR".red()
        }
    );
    println!("Time: {:?}", duration);

    println!();

    instant = std::time::Instant::now();
    let result = part2(&input);
    let duration = instant.elapsed();
    println!(
        "Part 2: {} {}",
        result,
        if result == 157223181032294 {
            "OK".green()
        } else {
            "ERROR".red()
        }
    );
    println!("Time: {:?}", duration);
}
