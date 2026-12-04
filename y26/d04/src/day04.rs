use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    file_content
        .trim()
        .lines()
        .map(|barcode| get_min_program_length(&barcode.as_bytes()))
        .sum()
}

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut combined = [0u8; 24000];
    let mut dst = 0;
    for c in file_content
        .as_bytes()
        .iter()
        .copied()
        .filter(|x| !x.is_ascii_whitespace())
    {
        combined[dst] = c;
        dst += 1;
    }

    get_min_program_length(&combined[..dst])
}

fn get_min_program_length(barcode: &[u8]) -> usize {
    'next_len: for len in 1..=barcode.len() {
        for mut pos in 0..len {
            let mut code = barcode[pos];

            pos += len;
            while pos < barcode.len() {
                let Some(next) = resolve_char(code, barcode[pos]) else {
                    continue 'next_len;
                };
                code = next;
                pos += len;
            }
        }
        return len;
    }
    unreachable!()
}

fn adjust(program: &mut [u8], barcode: &[u8]) -> bool {
    for (p, v) in program.iter_mut().zip(barcode.iter().copied()) {
        let Some(resolved) = resolve_char(*p, v) else {
            return false;
        };
        *p = resolved;
    }
    true
}

fn resolve_char(a: u8, b: u8) -> Option<u8> {
    if a == b'?' {
        return Some(b);
    }
    if b == b'?' || a == b {
        return Some(a);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use rstest::rstest;
    const EXAMPLE: &str = include_str!("../example.txt");
    const ACTUAL: &str = include_str!("../input.txt");
    #[rstest]
    #[case::example(EXAMPLE, "31")]
    #[case::actual(ACTUAL, "7934")]
    fn test_part1(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part1(input)), expected);
    }
    #[rstest]
    #[case::example(EXAMPLE, "16")]
    #[case::actual(ACTUAL, "1684")]
    fn test_part2(#[case] input: &str, #[case] expected: &str) {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::FmtSubscriber::builder()
                .without_time()
                .finish(),
        );
        assert_eq!(format!("{}", part2(input)), expected);
    }
}
