use fxhash::FxHashSet;
use itertools::Itertools;

const SAMPLE_1: &'static str = "
#.###
.##.#
##.##
.#.#.
.##.#
";

const SAMPLE_2: &'static str = "
.##..
.##.#
.....
#.##.
..##.
";

const SAMPLE_3: &'static str = "
#####
#####
#####
#####
#####
";

const SAMPLE_4: &'static str = "
.#...
....#
.....
#....
...#.
";

const SAMPLE_5: &'static str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

const SAMPLE_6: &'static str = "
#######
#######
#######
#######
#######
#######
#######
";

const INPUT: &'static str = include_str!("./inputs/day3.txt");

fn parse_input(input: &str) -> Trees {
    let mut field = FxHashSet::default();
    let mut max_x = 0;
    let mut max_y = 0;
    for (x, line) in input.trim().lines().enumerate() {
        for (y, ch) in line.chars().enumerate() {
            if ch == '#' {
                field.insert((x, y));
            }
            max_y = y;
        }
        max_x = x;
    }

    Trees {
        field,
        max_x,
        max_y,
    }
}

#[derive(Debug)]
struct Trees {
    field: FxHashSet<(usize, usize)>,
    max_x: usize,
    max_y: usize,
}

impl Trees {
    fn iter(&self) -> TreeIter {
        TreeIter::new(self.max_x, self.max_y)
    }

    fn valid_plain_square(&self, square: &Square) -> bool {
        let x = square.x;
        let y = square.y;
        let l = square.l;
        self.field.contains(&(x, y))
            && self.field.contains(&(x, y + l))
            && self.field.contains(&(x + l, y))
            && self.field.contains(&(x + l, y + l))
    }

    fn count_plain_squares(&self) -> usize {
        self.iter().filter(|square| self.valid_plain_square(square)).count()
    }

    fn num_valid_rotated_squares(&self, square: &Square) -> usize {
        let mut count = 0;
        let x = square.x;
        let y = square.y;
        let l = square.l;

        for offset in 0..square.l {
            if self.field.contains(&(x, y + offset))
                && self.field.contains(&(x + offset, y + l))
                && self.field.contains(&(x + l - offset, y))
                && self.field.contains(&(x + l, y + l - offset)) {
                count += 1;
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> usize {
        self.iter().map(|square| self.num_valid_rotated_squares(&square)).sum()
    }
}

struct Square {
    x: usize,
    y: usize,
    l: usize,
}

struct TreeIter {
    x: usize,
    y: usize,
    l: usize,
    max_x: usize,
    max_y: usize,
    done: bool,
}

impl TreeIter {
    fn new(max_x: usize, max_y: usize) -> Self {
        Self {
            x: 0,
            y: 0,
            l: 1,
            max_x,
            max_y,
            done: false,
        }
    }
}

impl Iterator for TreeIter {
    type Item = Square;

    fn next(&mut self) -> Option<Square> {
        let x = self.x;
        let y = self.y;
        let l = self.l;
        let max_x = self.max_x;
        let max_y = self.max_y;

        if self.done {
            return None;
        }

        let s = Square { x, y, l };
        if x == 0 && y == 0 && (x + l == max_x || y + l == max_y) {
            // Max square reached, finished
            self.done = true;
        }

        // Set up next square
        if x + l < max_x {
            self.x += 1;
        } else if y + l < max_y {
            self.x = 0;
            self.y += 1;
        } else {
            self.x = 0;
            self.y = 0;
            self.l += 1;
        }

        Some(s)
    }
}

#[test]
fn part_1() {
    assert_eq!(parse_input(SAMPLE_1).count_plain_squares(), 1);
    assert_eq!(parse_input(SAMPLE_2).count_plain_squares(), 2);
    assert_eq!(parse_input(SAMPLE_3).count_plain_squares(), 30);
    assert_eq!(parse_input(INPUT).count_plain_squares(), 371);
}

#[test]
fn part_2() {
    assert_eq!(parse_input(SAMPLE_4).count_rotated_squares(), 1);
    assert_eq!(parse_input(SAMPLE_5).count_rotated_squares(), 6);
    assert_eq!(parse_input(SAMPLE_6).count_rotated_squares(), 196);
    assert_eq!(parse_input(INPUT).count_rotated_squares(), 1907);
}
