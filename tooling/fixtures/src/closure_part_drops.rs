//! A closure that takes a part of a value with a destructor owns that part: it drops it when it
//! is dropped, or gives it up when it moves it out, and the rest of the value stays with its
//! owner, which drops only that.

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

fn pair(first: &'static str, second: &'static str) -> Pair {
    Pair {
        first: Noisy(first),
        second: Noisy(second),
    }
}

/// The reproduction of the issue: the closure gives its part up, the owner keeps the rest.
fn handed_back(pair: Pair) -> usize {
    let first = move || pair.first;
    first().0.len() + pair.second.0.len()
}

fn kept() {
    let pair = pair("kept first", "kept second");
    let keep = move || {
        let first = &pair.first;
        first.0.len()
    };
    println!("kept {} {}", keep(), keep());
    println!("still {}", pair.second.0);
}

fn consumed() {
    let pair = pair("consumed first", "consumed second");
    let consume = || drop(pair.first);
    println!("before");
    consume();
    println!("after {}", pair.second.0);
}

fn dropped_early() {
    let pair = pair("early first", "early second");
    let holder = move || {
        let second = &pair.second;
        second.0.len()
    };
    drop(holder);
    println!("closure gone, first {}", pair.first.0);
}

fn both_parts() {
    let pair = pair("left", "right");
    let left = move || {
        let first = &pair.first;
        first.0
    };
    let right = move || {
        let second = &pair.second;
        second.0
    };
    println!("{} {}", right(), left());
}

pub fn main() {
    println!("handed back {}", handed_back(pair("one", "three")));
    kept();
    consumed();
    dropped_early();
    both_parts();
}

/// The closure's part drops as the panic unwinds, and the owner's rest after it.
pub fn panic_case_closure_panics() {
    let pair = pair("unwound first", "unwound second");
    let fail = move || {
        let first = &pair.first;
        if !first.0.is_empty() {
            panic!("closure panics");
        }
    };
    fail();
}
