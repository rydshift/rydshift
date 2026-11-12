//! Closures handed to generic code inside what holds them: a vector, a deque, a hash map's values
//! and a box, each moved to the code that calls them, which drops what they own as Rust does; and
//! a closure given back inside a vector.

use std::collections::{HashMap, VecDeque};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn each<F: Fn() -> u8>(functions: Vec<F>) -> (u8, usize) {
    (
        functions.iter().map(|function| function()).sum(),
        functions.capacity(),
    )
}

fn boxed<F: Fn() -> u8>(function: Box<F>) -> u8 {
    function()
}

fn keyed<F: Fn() -> u8>(functions: HashMap<u8, F>) -> u8 {
    functions.values().map(|function| function()).sum()
}

fn queued<F: FnMut() -> u8>(mut functions: VecDeque<F>) -> u8 {
    functions.iter_mut().map(|function| function()).sum()
}

fn handed_back<F: Fn() -> u8>(function: F) -> Vec<F> {
    vec![function]
}

pub fn main() {
    let owned = Noisy(1);
    let mut functions = Vec::with_capacity(4);
    functions.push(move || owned.0 + 1);
    println!("{:?}", each(functions));
    println!("{}", boxed(Box::new(|| 2u8)));
    let captured = Noisy(3);
    println!("{}", keyed(HashMap::from([(1u8, move || captured.0)])));
    let mut counter = 0u8;
    println!(
        "{}",
        queued(VecDeque::from([|| {
            counter += 1;
            counter
        }]))
    );
    let back = handed_back(|| 7u8);
    println!(
        "{} end",
        back.first().map(|function| function()).unwrap_or_default()
    );
}
