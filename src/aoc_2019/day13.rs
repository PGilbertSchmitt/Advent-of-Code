use crate::{aoc_2019::intcode_cpu::{IntCPU, Program, StopPoint}};

use std::cmp::Ordering::*;

#[derive(PartialEq, Eq)]
enum Tile {
    Empty,
    Wall,
    Block,
    Paddle,
    Ball,
}

impl From<i64> for Tile {
    fn from(value: i64) -> Self {
        match value {
            0 => Tile::Empty,
            1 => Tile::Wall,
            2 => Tile::Block,
            3 => Tile::Paddle,
            4 => Tile::Ball,
            x => panic!("{x} is not a recognized tile ID"),
        }
    }
}

enum Joystick {
    Neutral,
    Left,
    Right,
}

impl Into<i64> for Joystick {
    fn into(self) -> i64 {
        match self {
            Joystick::Neutral => 0,
            Joystick::Left => -1,
            Joystick::Right => 1,
        }
    }
} 

struct Game {
    cpu: IntCPU,
    screen: Vec<Vec<Tile>>,
    blocks_remaining: u64,
    score: i64,
    ball_x: usize,
    paddle_x: usize,
}

impl Game {
    fn new(program: &Program) -> Self {
        Self {
            cpu: IntCPU::new(program),
            blocks_remaining: 0,
            screen: Vec::new(),
            score: 0,
            ball_x: 0,
            paddle_x: 0,
        }
    }
    
    fn init_game(&mut self, start: bool) {
        if start {
            self.cpu.init(0, 2);
        }
        self.handle_output();
    }

    fn over(&self) -> bool {
        !self.cpu.unfinished()
    }

    fn handle_output(&mut self) {
        let mut triple = Vec::with_capacity(3);
        loop {
            match self.cpu.next() {
                StopPoint::Halt | StopPoint::Input => break,
                StopPoint::Output(value) => {
                    triple.push(value);
                    if triple.len() == 3 {
                        self.update_screen(triple[0], triple[1], value);
                        triple.clear();
                    }
                }
            }
        }
    }

    fn game_step(&mut self) {
        self.cpu.push_input(self.best_move().into());
        self.handle_output();
    }

    fn update_screen(&mut self, x: i64, y: i64, value: i64) {
        if x == -1 && y == 0 {
            self.score = value;
        } else {
            let x = x as usize;
            let y = y as usize;
            if self.screen.len() <= y {
                self.screen.resize_with(y + 1, || Vec::with_capacity(x));
            }
            let row = self.screen.get_mut(y).unwrap();
            if row.len() <= x {
                row.resize_with(x + 1, || Tile::Empty);
            }
            let tile: Tile = value.into();
            match tile {
                Tile::Ball => {
                    self.ball_x = x;
                }
                Tile::Paddle => {
                    self.paddle_x = x;
                }
                Tile::Block => {
                    self.blocks_remaining += 1;
                }
                _ => {}
            }
            row[x] = tile;
        }
    }

    fn best_move(&self) -> Joystick {
        match self.paddle_x.cmp(&self.ball_x) {
            Equal => Joystick::Neutral,
            Less => Joystick::Right,
            Greater => Joystick::Left,
        }
    }
}

#[test]
fn solutions() {
    let program = IntCPU::parse_program(INPUT);

    let mut game = Game::new(&program);
    game.init_game(true);
    assert_eq!(239, game.blocks_remaining);

    while !game.over() {
        game.game_step();
    }
    assert_eq!(12099, game.score);
}

const INPUT: &str = include_str!("./inputs/day13.txt");
