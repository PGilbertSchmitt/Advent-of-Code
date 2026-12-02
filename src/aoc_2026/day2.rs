use std::collections::HashMap;

const SAMPLE1: &'static str = "obbvb";
const SAMPLE2: &'static str = "rybryb";
const INPUT: &'static str = include_str!("./inputs/day2.txt");

fn parse_ins(input: &str) -> Vec<i32> {
    input.chars().map(|ch| {
        match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid char '{ch}', expected one of 'roygbv'")
        }
    }).collect()
}

fn forward(cur: i32, last: i32) -> i32 {
    if cur > last {
        cur - last
    } else {
        (6 - last) + cur
    }
}

fn total_dist_covered(input: &str) -> i32 {
    let mut total = 0;
    let mut last: i32 = 0;

    let ins = parse_ins(input);
    for x in ins {
        total += forward(x, last);
        last = x;
    }

    total
}

fn max_possible_distance(input: &str) -> i32 {
    let ins_tally = parse_ins(input)
        .into_iter()
        .fold(HashMap::<i32, i32>::new(), |mut hm, x| {
            hm.entry(x)
                .and_modify(|total| *total += 1)
                .or_insert(1);
            hm
        });

    let r_count = *ins_tally.get(&0).unwrap_or(&0);
    let o_count = *ins_tally.get(&5).unwrap_or(&0);
    let y_count = *ins_tally.get(&4).unwrap_or(&0);
    let g_count = *ins_tally.get(&3).unwrap_or(&0);
    let b_count = *ins_tally.get(&2).unwrap_or(&0);
    let v_count = *ins_tally.get(&1).unwrap_or(&0);
    
    // Since the robot starts on 'r' (0), those are processed first. Then the remaining
    // colors are processed in order of highest value ('v', 5) to lowest value ('o', 1)
    let mut last = 0;
    let mut total: i32 = r_count * 6;
    if v_count > 0 {
        total += forward(5, last) + ((v_count - 1) * 6);
        last = 5;
    }
    if b_count > 0 {
        total += forward(4, last) + ((b_count - 1) * 6);
        last = 4;
    }
    if g_count > 0 {
        total += forward(3, last) + ((g_count - 1) * 6);
        last = 3;
    }
    if y_count > 0 {
        total += forward(2, last) + ((y_count - 1) * 6);
        last = 2;
    }
    if o_count > 0 {
        total += forward(1, last) + ((o_count - 1) * 6);
    }

    total
}

#[test]
fn part_1() {
    assert_eq!(total_dist_covered(SAMPLE1), 16);
    assert_eq!(total_dist_covered(INPUT), 3930);
}

#[test]
fn part_2() {
    assert_eq!(max_possible_distance(SAMPLE2), 32);
    assert_eq!(max_possible_distance(INPUT), 6433);
}
