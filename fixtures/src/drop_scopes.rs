//! Drops at the end of a scope, for values that are never moved: a block, nested blocks, a
//! loop body left by `break` and `continue`, an early return, `?`, a parameter, and the fields
//! of a struct after its own `Drop`, in the order Rust runs them.

use std::num::ParseIntError;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    first: Noisy,
    second: Noisy,
}

struct Tagged {
    label: &'static str,
    inner: Noisy,
}

impl Drop for Tagged {
    fn drop(&mut self) {
        println!("drop tagged {}", self.label);
    }
}

fn early(flag: bool) -> i32 {
    let guard = Noisy("guard");
    if flag {
        let nested = Noisy("nested");
        println!("returning past {} and {}", nested.0, guard.0);
        return 1;
    }
    println!("late");
    2
}

fn looped(limit: i32) -> i32 {
    let mut total = 0;
    for index in 0..limit {
        let each = Noisy("each");
        if index == 2 {
            println!("break past {}", each.0);
            break;
        }
        if index == 0 {
            continue;
        }
        total += index;
    }
    total
}

fn fallible(input: &str) -> Result<i32, ParseIntError> {
    let guard = Noisy("fallible");
    let value = input.parse::<i32>()?;
    println!("parsed {value} under {}", guard.0);
    Ok(value)
}

fn shadowed() {
    let value = Noisy("first binding");
    println!("holding {}", value.0);
    let value = Noisy("second binding");
    println!("holding {}", value.0);
}

pub fn main() {
    let outer = Noisy("outer");
    {
        let inner = Noisy("inner");
        let second = Noisy("second");
        println!("in block with {} and {}", inner.0, second.0);
    }
    let pair = Pair {
        first: Noisy("first field"),
        second: Noisy("second field"),
    };
    let tagged = Tagged {
        label: "tag",
        inner: Noisy("inside tagged"),
    };
    println!("{} {} {}", pair.first.0, pair.second.0, tagged.inner.0);
    println!("early {}", early(true));
    println!("early {}", early(false));
    println!("looped {}", looped(4));
    println!("{} {}", fallible("12").is_ok(), fallible("x").is_ok());
    shadowed();
    println!("end with {}", outer.0);
}
