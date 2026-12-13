use rustc_hash::FxHashMap;

use crate::chip::Chip;
use crate::room::{Room, RoomId};

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    solve(file_content, 9)
}

fn solve(file_content: &str, expansions: usize) -> usize {
    let rooms = Room::parse_many(file_content)
        .map(|room| (room.ty, room))
        .collect::<FxHashMap<RoomId, Room>>();

    let mut chips = rooms
        .values()
        .map(|r| (r.ty, Chip::from_mundane(r.ty, &r.mundane)))
        .collect::<FxHashMap<_, _>>();

    for _ in 1..=expansions {
        chips = rooms
            .values()
            .map(|r| (r.ty, Chip::from_chips(&rooms, &chips, r.ty)))
            .collect()
    }

    let requested_chip = chips.get(&RoomId::from(b'T')).unwrap();

    requested_chip
        .iter_connections()
        .filter_map(|((p1, p2), c)| {
            (p1.side.is_horizontal() && p2.side.is_horizontal() && p1.side != p2.side).then_some(c)
        })
        .min()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");

    #[rstest]
    #[case::example(EXAMPLE, 0, "6")]
    #[case::example(EXAMPLE, 1, "40")]
    #[case::example(EXAMPLE, 2, "222")]
    #[case::example(EXAMPLE, 3, "1168")]
    #[case::example(EXAMPLE, 4, "6006")]
    #[case::actual(ACTUAL, 0, "30")]
    #[case::actual(ACTUAL, 1, "1250")]
    fn test_part1(#[case] input: &str, #[case] expansions: usize, #[case] expected: &str) {
        use crate::day12::solve;

        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", solve(input, expansions)), expected);
    }
}
