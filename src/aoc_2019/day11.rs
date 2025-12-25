use fxhash::FxHashMap;

use crate::{
    aoc_2019::intcode_cpu::{IntCPU, Program, StopPoint},
    util::{dir::Dir, pair::Pair},
};

const INPUT: &str = include_str!("./inputs/day11.txt");

struct Robot {
    dir: Dir,
    loc: Pair,
    brain: IntCPU,
    hull: FxHashMap<Pair, i64>,
}

impl Robot {
    fn new(program: &Program, starting_square: i64) -> Self {
        let mut hull = FxHashMap::default();
        hull.insert(Pair(0, 0), starting_square);
        Self {
            dir: Dir::Up,
            loc: Pair(0, 0),
            brain: IntCPU::new(program),
            hull,
        }
    }

    fn paint_hull(&mut self) {
        // First output in a pair is a paint
        let mut painting = true;
        loop {
            match self.brain.next() {
                StopPoint::Halt => break,
                StopPoint::Input => {
                    let value = *self.hull.get(&self.loc).unwrap_or(&0);
                    self.brain.push_input(value);
                }
                StopPoint::Output(value) => {
                    // Outputs happen in pairs. First it's a paint, then it's a turn+move
                    if painting {
                        self.hull.insert(self.loc, value);
                        painting = false;
                    } else {
                        self.dir = if value == 0 {
                            self.dir.turn_left()
                        } else {
                            self.dir.turn_right()
                        };
                        self.dir.move_pair(&mut self.loc, 1);
                        painting = true;
                    }
                }
            }
        }
    }

    fn painted_spaces(&self) -> usize {
        self.hull.len()
    }

    fn _print_hull(&self) {
        let (min_x, max_x, min_y, max_y) = self.hull.iter().fold((0, 0, 0, 0), |prev, (key, _)| {
            (
                prev.0.min(key.0),
                prev.1.max(key.0),
                prev.2.min(key.1),
                prev.3.max(key.1),
            )
        });

        for y in min_y..max_y + 1 {
            for x in min_x..max_x + 1 {
                let hull_value = *self.hull.get(&Pair(x, y)).unwrap_or(&0);
                print!("{}", if hull_value == 0 { "  " } else { "##" });
            }
            println!("");
        }
        println!("X: {min_x} => {max_x}\nY: {min_y} => {max_y}");
    }
}

#[test]
fn solutions() {
    let program = IntCPU::parse_program(INPUT);
    let mut robot = Robot::new(&program, 0);
    robot.paint_hull();
    assert_eq!(2511, robot.painted_spaces());

    let mut robot = Robot::new(&program, 1);
    robot.paint_hull();
    // robot._print_hull(); // Should print 'HJKJKGPH' to console

    // Not part of the problem for part 2, but at least this validates the consistent behavior of the intcode computer
    assert_eq!(249, robot.painted_spaces());
}
