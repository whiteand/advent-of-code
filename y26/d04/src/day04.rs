use itertools::Itertools;

#[tracing::instrument(skip(file_content))]
pub fn part1(file_content: &str) -> usize {
    let mut res: Vec<u8> = Vec::with_capacity(file_content.len());
    file_content
        .trim()
        .lines()
        .map(|barcode| get_minimal_program_length(&mut res, &barcode.as_bytes()))
        .sum()
}

fn get_minimal_program_length(res: &mut Vec<u8>, barcode: &[u8]) -> usize {
    'next_len: for len in 1..=barcode.len() {
        res.clear();
        res.extend_from_slice(&barcode[0..len]);
        for j in 1.. {
            let offset = j * len;
            if offset >= barcode.len() {
                break;
            }
            if !adjust(
                res.as_mut_slice(),
                &barcode[j * len..(j * len + len).min(barcode.len())],
            ) {
                continue 'next_len;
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

#[tracing::instrument(skip(file_content))]
pub fn part2(file_content: &str) -> usize {
    let mut scratch = Vec::with_capacity(file_content.len());
    let joined = file_content.lines().map(|line| line.trim()).join("");
    get_minimal_program_length(&mut scratch, joined.as_bytes())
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
