use std::collections::HashSet;

const SAMPLE1: &'static str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

const SAMPLE2: &'static str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

const INPUT: &'static str = include_str!("./inputs/day4.txt");

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Code {
    R,
    O,
    Y,
    G,
    B,
    V,
    Q,
}

type Barcode = Vec<Code>;

fn parse_input(input: &str) -> Vec<Barcode> {
    input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|ch| match ch {
                    'r' => Code::R,
                    'o' => Code::O,
                    'y' => Code::Y,
                    'g' => Code::G,
                    'b' => Code::B,
                    'v' => Code::V,
                    '?' => Code::Q,
                    _ => panic!("Unexpected input '{ch}', should be one of 'roygbv?'"),
                })
                .collect()
        })
        .collect()
}

fn barcode_by_rows(barcode: &Barcode, row_len: usize) -> bool {
    let rows: Vec<Barcode> = barcode
        .chunks(row_len)
        .map(|chunk| chunk.to_vec())
        .collect();

    for i in 0..row_len {
        let mut uniq = rows
            .iter()
            .filter_map(|row| row.get(i).map(|c| c.clone()))
            .collect::<HashSet<Code>>();

        uniq.remove(&Code::Q);
            
        if uniq.len() > 1 {
            return false;
        }
    }

    true
}

fn shortest_seq_len(barcode: Barcode) -> usize {
    for len in 1..barcode.len() {
        if barcode_by_rows(&barcode, len) {
            return len;
        }
    }
    barcode.len()
}

fn fewest_instructions(input: &str) -> usize {
    parse_input(input)
        .into_iter()
        .map(|barcode| shortest_seq_len(barcode.clone()))
        .sum()
}

fn join_input(input: &str) -> String {
    input.replace("\n", "")
}

#[test]
fn part_1() {
    assert_eq!(fewest_instructions(SAMPLE1), 16);
    assert_eq!(fewest_instructions(INPUT), 7934);
}

#[test]
fn part_2() {
    assert_eq!(fewest_instructions(&join_input(SAMPLE2)), 16);
    assert_eq!(fewest_instructions(&join_input(INPUT)), 1684);
}
