use std::{cmp::Ordering, collections::HashMap};

use itertools::Itertools;

const SAMPLE: &'static str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

const INPUT: &'static str = include_str!("inputs/day1.txt");

fn tally(input: &str) -> HashMap<u32, u32> {
    let mut map = HashMap::new();
    for line in input.trim().split("\n") {
        let x: u32 = line.trim().parse().unwrap();
        map.entry(x).and_modify(|count| *count += 1).or_insert(1);
    }

    map
}

fn count_cmp(pair: &(u32, u32), other: &(u32, u32)) -> Ordering {
    pair.1.cmp(&other.1)
}

fn sort_ids(input: &str) -> Vec<(u32, u32)> {
    let t = tally(input);
    t.into_iter()
        .sorted_by(|pair: &(u32, u32), other: &(u32, u32)| count_cmp(pair, other))
        .collect::<Vec<(u32, u32)>>()
}

fn top_three_product(input: &str) -> u32 {
    let mut sorted_ids = sort_ids(input);
    sorted_ids.pop().unwrap().0 * sorted_ids.pop().unwrap().0 * sorted_ids.pop().unwrap().0
}

fn bottom_three_product(input: &str) -> u32 {
    let mut sorted_ids: Vec<(u32, u32)> = sort_ids(input).into_iter().rev().collect();
    sorted_ids.pop().unwrap().0 * sorted_ids.pop().unwrap().0 * sorted_ids.pop().unwrap().0
}

#[test]
fn part_1() {
    assert_eq!(top_three_product(SAMPLE), 186276);
    assert_eq!(top_three_product(INPUT), 43117448);
}

#[test]
fn part_2() {
    assert_eq!(bottom_three_product(SAMPLE), 193050);
    assert_eq!(bottom_three_product(INPUT), 9623400);
}
