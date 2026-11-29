//! `for` loops over values with a destructor: each item is the body's, dropped where an iteration
//! ends unless it moves, and what the loop iterates is dropped once the loop ends, however it ends.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy(base: u32, count: u32) -> Vec<Noisy> {
    (0..count).map(|offset| Noisy(base + offset)).collect()
}

fn first_over(values: Vec<Noisy>, limit: u32) -> Option<u32> {
    for value in values {
        if value.0 > limit {
            return Some(value.0);
        }
        println!("seen {}", value.0);
    }
    None
}

fn keep_odd(values: Vec<Noisy>) -> Vec<Noisy> {
    let mut kept = Vec::new();
    for value in values {
        if value.0 % 2 == 1 {
            kept.push(value);
            continue;
        }
        println!("skip {}", value.0);
    }
    kept
}

pub fn main() {
    println!("whole");
    for value in noisy(0, 3) {
        println!("body {}", value.0);
    }
    println!("break");
    for value in noisy(10, 4) {
        if value.0 == 11 {
            break;
        }
        println!("body {}", value.0);
    }
    println!("return");
    println!("found {:?}", first_over(noisy(20, 4), 21));
    println!("moved");
    let kept = keep_odd(noisy(30, 4));
    println!("kept {}", kept.len());
    drop(kept);
    println!("array");
    for value in [Noisy(40), Noisy(41)] {
        println!("body {}", value.0);
    }
    println!("adapted");
    for value in noisy(50, 4).into_iter().skip(1).take(2) {
        println!("body {}", value.0);
    }
    println!("borrowed");
    let mut iterator = noisy(60, 4).into_iter();
    for value in &mut iterator {
        if value.0 == 61 {
            break;
        }
    }
    println!("left {}", iterator.len());
    drop(iterator);
    println!("labelled");
    'outer: for outer in noisy(70, 2) {
        for inner in noisy(80, 3) {
            if inner.0 == 81 {
                continue 'outer;
            }
            println!("pair {} {}", outer.0, inner.0);
        }
    }
    println!("end");
}

pub fn panic_case_body_panics() {
    for value in noisy(90, 4) {
        if value.0 == 91 {
            panic!("stopped at {}", value.0);
        }
        println!("body {}", value.0);
    }
}
