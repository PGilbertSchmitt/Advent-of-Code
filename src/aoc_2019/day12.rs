use std::cmp::Ordering;

use logos::Logos;

use crate::util::{least_common_multiple, trip::Trip};

const SAMPLE_1: &str = "
<x=-1, y=0, z=2>
<x=2, y=-10, z=-7>
<x=4, y=-8, z=8>
<x=3, y=5, z=-1>";

const SAMPLE_2: &str = "
<x=-8, y=-10, z=0>
<x=5, y=5, z=10>
<x=2, y=-7, z=3>
<x=9, y=-8, z=-3>";

const INPUT: &str = include_str!("./inputs/day12.txt");

fn parse_value(slice: &str) -> i64 {
    slice[2..].parse().unwrap()
}

#[derive(Logos)]
#[logos(skip r"[<>, \n]")]
enum Token {
    #[regex("x=-?[0-9]+", |lex| parse_value(lex.slice()))]
    X(i64),
    #[regex("y=-?[0-9]+", |lex| parse_value(lex.slice()))]
    Y(i64),
    #[regex("z=-?[0-9]+", |lex| parse_value(lex.slice()))]
    Z(i64),
}

#[derive(PartialEq, Eq, Clone, Debug)]
struct Quad(i64, i64, i64, i64);

#[derive(Debug)]
struct Body {
    location: Trip,
    velocity: Trip,
}

impl Body {
    fn new(x: i64, y: i64, z: i64) -> Self {
        Self {
            location: Trip(x, y, z),
            velocity: Trip::origin(),
        }
    }

    fn apply_gravity_all(&mut self, other: &mut Self) {
        self.apply_gravity_x(other);
        self.apply_gravity_y(other);
        self.apply_gravity_z(other);
    }
    fn apply_gravity_x(&mut self, other: &mut Self) {
        Self::gravity_effect(self.location.0.cmp(&other.location.0), &mut self.velocity.0, &mut other.velocity.0);
    }
    fn apply_gravity_y(&mut self, other: &mut Self) {
        Self::gravity_effect(self.location.1.cmp(&other.location.1), &mut self.velocity.1, &mut other.velocity.1);
    }
    fn apply_gravity_z(&mut self, other: &mut Self) {
        Self::gravity_effect(self.location.2.cmp(&other.location.2), &mut self.velocity.2, &mut other.velocity.2);
    }

    fn apply_velocity_all(&mut self) {
        self.apply_velocity_x();
        self.apply_velocity_y();
        self.apply_velocity_z();
    }
    fn apply_velocity_x(&mut self) {
        self.location.0 += self.velocity.0;
    }
    fn apply_velocity_y(&mut self) {
        self.location.1 += self.velocity.1;
    }
    fn apply_velocity_z(&mut self) {
        self.location.2 += self.velocity.2;
    }

    fn energy(&self) -> i64 {
        self.kin() * self.pot()
    }

    fn kin(&self) -> i64 {
        self.velocity.0.abs() + self.velocity.1.abs() + self.velocity.2.abs()
    }

    fn pot(&self) -> i64 {
        self.location.0.abs() + self.location.1.abs() + self.location.2.abs()
    }

    fn gravity_effect(order: Ordering, left: &mut i64, right: &mut i64) {
        match order {
            Ordering::Less => {
                *left += 1;
                *right -= 1;
            }
            Ordering::Greater => {
                *left -= 1;
                *right += 1;
            }
            Ordering::Equal => {}
        }
    }
}

type System = (Body, Body, Body, Body);

fn parse_positions(input: &str) -> System {
    let mut bodies = Vec::new();
    let mut tokens = Token::lexer(input);
    let mut x = 0;
    let mut y = 0;
    while let Some(Ok(token)) = tokens.next() {
        match token {
            Token::X(_x) => { x = _x; }
            Token::Y(_y) => { y = _y; }
            Token::Z(z) => {
                bodies.push(Body::new(x, y, z));
            }
        }
    }
    
    (
        bodies.pop().unwrap(),
        bodies.pop().unwrap(),
        bodies.pop().unwrap(),
        bodies.pop().unwrap(),
    )
}

fn step_system((io, europa, ganymede, callisto): &mut System) {
    io.apply_gravity_all(europa);
    io.apply_gravity_all(ganymede);
    io.apply_gravity_all(callisto);
    europa.apply_gravity_all(ganymede);
    europa.apply_gravity_all(callisto);
    ganymede.apply_gravity_all(callisto);

    io.apply_velocity_all();
    europa.apply_velocity_all();
    ganymede.apply_velocity_all();
    callisto.apply_velocity_all();
}

fn get_energy_after_x_steps(mut system: System, steps: usize) -> i64 {
    for _ in 0..steps {
        step_system(&mut system);
    }
    system.0.energy() + system.1.energy() + system.2.energy() + system.3.energy()
}

/**
 * PART 2
 */

fn step_plane(pos: &mut Quad, vel: &mut Quad) {
    Body::gravity_effect(pos.0.cmp(&pos.1), &mut vel.0, &mut vel.1);
    Body::gravity_effect(pos.0.cmp(&pos.2), &mut vel.0, &mut vel.2);
    Body::gravity_effect(pos.0.cmp(&pos.3), &mut vel.0, &mut vel.3);
    Body::gravity_effect(pos.1.cmp(&pos.2), &mut vel.1, &mut vel.2);
    Body::gravity_effect(pos.1.cmp(&pos.3), &mut vel.1, &mut vel.3);
    Body::gravity_effect(pos.2.cmp(&pos.3), &mut vel.2, &mut vel.3);

    pos.0 += vel.0;
    pos.1 += vel.1;
    pos.2 += vel.2;
    pos.3 += vel.3;
}

fn get_cycles(mut pos: Quad, mut vel: Quad) -> i64 {
    let cur_pos = pos.clone();
    let cur_vel = vel.clone();
    step_plane(&mut pos, &mut vel);
    let mut count = 1;
    while pos != cur_pos || vel != cur_vel {
        step_plane(&mut pos, &mut vel);
        count += 1;
    }
    count
}

fn get_system_cycles((io, eu, ga, ca): &System) -> (i64, i64, i64) {
    let x_pos = Quad(io.location.0, eu.location.0, ga.location.0, ca.location.0);
    let x_vel = Quad(io.velocity.0, eu.velocity.0, ga.velocity.0, ca.velocity.0);
    let x_cycles = get_cycles(x_pos, x_vel);

    let y_pos = Quad(io.location.1, eu.location.1, ga.location.1, ca.location.1);
    let y_vel = Quad(io.velocity.1, eu.velocity.1, ga.velocity.1, ca.velocity.1);
    let y_cycles = get_cycles(y_pos, y_vel);

    let z_pos = Quad(io.location.2, eu.location.2, ga.location.2, ca.location.2);
    let z_vel = Quad(io.velocity.2, eu.velocity.2, ga.velocity.2, ca.velocity.2);
    let z_cycles = get_cycles(z_pos, z_vel);

    (x_cycles, y_cycles, z_cycles)
}

fn combine_cycles(cycles: (i64, i64, i64)) -> i64 {
    least_common_multiple(cycles.0, least_common_multiple(cycles.1, cycles.2))
}

#[test]
fn samples() {
    let system = parse_positions(SAMPLE_1);
    let cycles = get_system_cycles(&system);
    assert_eq!(179, get_energy_after_x_steps(system, 10));
    assert_eq!(2772, combine_cycles(cycles));

    let system = parse_positions(SAMPLE_2);
    let cycles = get_system_cycles(&system);
    assert_eq!(1940, get_energy_after_x_steps(system, 100));
    assert_eq!(4_686_774_924, combine_cycles(cycles));
}

#[test]
fn solutions() {
    let system = parse_positions(INPUT);
    let cycles = get_system_cycles(&system);
    assert_eq!(12082, get_energy_after_x_steps(system, 1000));
    assert_eq!(295_693_702_908_636, combine_cycles(cycles));
}
