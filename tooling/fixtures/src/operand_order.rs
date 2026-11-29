//! Operands are evaluated left to right: an operand keeps the value it had when it was
//! evaluated, whatever a later operand of the same call, tuple or struct then changes.

struct Reading {
    before: i32,
    after: i32,
}

fn pair(left: i32, right: i32) -> i32 {
    println!("pair {left} {right}");
    left * 10 + right
}

fn lengths(before: usize, after: usize) -> usize {
    println!("lengths {before} {after}");
    after - before
}

fn bump(value: &mut i32) -> i32 {
    *value += 1;
    *value
}

pub fn main() {
    let mut count = 1;
    let result = pair(count, {
        count += 1;
        count
    });
    println!("{result} {count}");
    let mut other = 5;
    let second = pair(other, bump(&mut other));
    println!("{second} {other}");
    let mut text = String::from("a");
    let grown = lengths(text.len(), {
        text.push('b');
        text.len()
    });
    println!("{grown} {text}");
    let mut step = 3;
    let reading = Reading {
        before: step,
        after: {
            step *= 2;
            step
        },
    };
    println!("{} {}", reading.before, reading.after);
    let tuple = (step, {
        step += 1;
        step
    });
    println!("{} {}", tuple.0, tuple.1);
    let sum = step + {
        step = 100;
        step
    };
    println!("{sum} {step}");
}
