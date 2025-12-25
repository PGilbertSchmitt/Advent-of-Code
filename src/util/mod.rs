use md5::Context;

pub mod dir;
pub mod heap;
pub mod pair;
pub mod trip;

pub fn generate_hash(input: &[u8]) -> [u8; 16] {
    let mut ctx = Context::new();
    ctx.consume(input);
    ctx.finalize().0
}

pub fn generate_padded_hash(base: &[u8], padding: usize) -> [u8; 16] {
    let mut ctx = Context::new();
    ctx.consume(base);
    ctx.consume(padding.to_string().as_bytes());
    ctx.finalize().0
}

fn factors(x: i64) -> Vec<i64> {
    let mut fs = Vec::with_capacity((x / 4) as usize);
    let mut highest_known_factor = x;

    for value in 2..x {
        if value >= highest_known_factor {
            break;
        }
        if x % value == 0 {
            fs.push(value);
            let other_factor = x / value;
            if other_factor != value {
                fs.push(other_factor);
                highest_known_factor = other_factor;
            } else {
                break;
            }
        }
    }

    fs.push(x);
    fs.sort();
    fs.into_iter().rev().collect()
}

pub fn greatest_common_divisor(x: i64, y: i64) -> Option<i64> {
    if x == 0 {
        return Some(y);
    }
    if y == 0 {
        return Some(x);
    }
    if x == y {
        return Some(x);
    }
    let x_factors = factors(x);
    if x_factors.is_empty() {
        return None;
    }
    let y_factors = factors(y);
    if y_factors.is_empty() {
        return None;
    }

    x_factors.iter().find(|&xf| y_factors.contains(xf)).copied()
}

pub fn least_common_multiple(x: i64, y: i64) -> i64 {
    match greatest_common_divisor(x, y) {
        Some(gcd) => x * y / gcd,
        None => x * y,
    }
}

#[test]
fn lowest_common_factor_test() {
    assert_eq!(None, greatest_common_divisor(5, 7));
    assert_eq!(Some(2), greatest_common_divisor(4, 6));
    assert_eq!(Some(4), greatest_common_divisor(4, 8));
    assert_eq!(Some(3), greatest_common_divisor(3, 9));
    assert_eq!(Some(3), greatest_common_divisor(6, 9));
}
