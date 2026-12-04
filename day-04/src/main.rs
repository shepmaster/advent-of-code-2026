const INPUT: &str = include_str!("../input.txt");

fn main() {
    let part1 = sum_of_minimum_instructions(INPUT);
    eprintln!("{part1}");
    assert_eq!(part1, 7893);

    let part2 = minimum_instructions_no_newlines(INPUT);
    eprintln!("{part2}");
    assert_eq!(part2, 1995);
}

fn sum_of_minimum_instructions(barcodes: &str) -> usize {
    barcodes.lines().map(minimum_instructions).sum()
}

fn minimum_instructions_no_newlines(barcodes: &str) -> usize {
    let barcode = barcodes.replace("\n", "");
    minimum_instructions(&barcode)
}

fn minimum_instructions(barcode: &str) -> usize {
    // eprintln!(":: {barcode}");

    let colors = barcode.as_bytes();
    (1..colors.len())
        .find(|&chunk_len| {
            let chunks = colors.chunks(chunk_len).collect::<Vec<_>>();
            let mut cursor = &chunks[..];
            while let [head, tail @ ..] = cursor {
                // eprintln!("{}", str::from_utf8(head).unwrap());

                let this_set_matches = tail.iter().all(|t| barcode_equal(head, t));
                if !this_set_matches {
                    return false;
                }

                cursor = tail;
            }

            // eprintln!("-> {}", str::from_utf8(chunks[0]).unwrap());
            true
        })
        .unwrap_or(colors.len())
}

fn barcode_equal(f: &[u8], c: &[u8]) -> bool {
    f.iter()
        // Allow mapping a shorter chunk to a longer
        .zip(c)
        .all(|(&a, &b)| a == b'?' || b == b'?' || a == b)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_a() {
        assert_eq!(3, minimum_instructions("rgbrgbrgbr"));
    }

    #[test]
    fn part_1_b() {
        assert_eq!(2, minimum_instructions("?rv"));
    }

    #[test]
    fn part_1_c() {
        assert_eq!(5, minimum_instructions("o??v???y"));
    }

    #[test]
    fn part_1_d() {
        assert_eq!(4, minimum_instructions("??bg?v??"));
    }

    #[test]
    fn part_1_e() {
        assert_eq!(1, minimum_instructions("??b?????"));
    }

    #[test]
    fn part_1_f() {
        assert_eq!(1, minimum_instructions("???"));
    }

    #[test]
    fn part_1_all_unique() {
        assert_eq!(6, minimum_instructions("roygbv"));
    }

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn part_2() {
        assert_eq!(16, minimum_instructions_no_newlines(EXAMPLE));
    }
}
