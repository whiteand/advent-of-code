use advent_utils::glam::IVec2;

pub fn parse_prolog(input: &str) -> ([(usize, IVec2); 3], usize, &str) {
    let mut nums_it = advent_utils::parse::nums::<usize>(input);

    let known = [
        (
            nums_it.next().unwrap(),
            IVec2::new(
                nums_it.next().unwrap() as i32,
                nums_it.next().unwrap() as i32,
            ),
        ),
        (
            nums_it.next().unwrap(),
            IVec2::new(
                nums_it.next().unwrap() as i32,
                nums_it.next().unwrap() as i32,
            ),
        ),
        (
            nums_it.next().unwrap(),
            IVec2::new(
                nums_it.next().unwrap() as i32,
                nums_it.next().unwrap() as i32,
            ),
        ),
    ];
    let expected_id = nums_it.next().unwrap();

    (known, expected_id, nums_it.rest_str().trim())
}
