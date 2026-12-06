// Parsing this is probably a fun excercise, but a little unnecessary since there are only 9 total buttons in the real input.
// SAMPLE |> [9] [*9] [/2] [1->9] [oct] [bksp]
// INPUT  |> [bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]

use std::collections::HashSet;

enum Button {
    Append(u32),
    Times(u32),
    DivBy(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

const SAMPLE: [Button; 6] = [
    Button::Append(9),
    Button::Times(9),
    Button::DivBy(2),
    Button::Replace(1, 9),
    Button::Oct,
    Button::Bksp,
];

const INPUT: [Button; 9] = [
    Button::Bksp,
    Button::Append(9),
    Button::Append(2),
    Button::Times(5),
    Button::Oct,
    Button::Replace(1, 9),
    Button::Replace(0, 3),
    Button::Times(9),
    Button::DivBy(2),
];

fn apply(value: u32, button: &Button) -> u32 {
    match button {
        Button::Append(x) => {
            if value == 0 {
                *x
            } else {
                value * 10 + x
            }
        }
        Button::Bksp => {
            if value < 10 {
                0
            } else {
                value / 10
            }
        }
        Button::Oct => prs(&format!("{value:o}")),
        Button::Times(x) => value * x,
        Button::DivBy(x) => value / x,
        Button::Replace(x, y) => prs(&value.to_string().replace(&x.to_string(), &y.to_string())),
    }
}

fn prs(s: &str) -> u32 {
    s.parse().unwrap()
}

fn three_press_values(input: &[Button]) -> u32 {
    let len = input.len();
    let mut uniq_values = HashSet::<u32>::new();

    for x in 0..len {
        let x_value = apply(0, &input[x]);

        for y in 0..len {
            let y_value = apply(x_value, &input[y]);

            for z in 0..len {
                let z_value = apply(y_value, &input[z]);
                uniq_values.insert(z_value);
            }
        }
    }

    uniq_values.iter().sum()
}

fn all_possible_values(input: &[Button]) -> u32 {
    let mut queue = vec![0];
    let mut visited = HashSet::<u32>::new();
    visited.insert(0);

    while let Some(current) = queue.pop() {
        for button in input {
            let next_value = apply(current, button);
            if next_value < 10_000 && !visited.contains(&next_value) {
                visited.insert(next_value);
                queue.push(next_value);
            }
        }
    }

    visited.iter().sum()
}

#[test]
fn part_1() {
    assert_eq!(three_press_values(&SAMPLE), 4268);
    assert_eq!(three_press_values(&INPUT), 18798);
}

#[test]
fn part_2() {
    assert_eq!(all_possible_values(&SAMPLE), 35332647);
    assert_eq!(all_possible_values(&INPUT), 41088027);
}
