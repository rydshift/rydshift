//! `RefCell`: its guards release their borrow where they are dropped, as a local at the end of
//! its scope, as a temporary at the end of its statement or condition, and through `drop`.

use std::cell::RefCell;

struct Counter {
    hits: u32,
    name: &'static str,
}

fn bump(counter: &RefCell<Counter>) -> u32 {
    let mut guard = counter.borrow_mut();
    guard.hits += 1;
    guard.hits
}

fn total(values: &RefCell<Vec<i32>>) -> i32 {
    values.borrow().iter().sum()
}

fn grow(values: &RefCell<Vec<i32>>, limit: usize) {
    while values.borrow().len() < limit {
        let next = values.borrow().len() as i32;
        values.borrow_mut().push(next * 2);
    }
}

fn pick(values: &RefCell<Vec<i32>>, which: u8) -> i32 {
    match which {
        0 => values.borrow().len() as i32,
        1 => values.borrow().iter().sum(),
        _ => {
            values.borrow_mut().push(-1);
            -1
        }
    }
}

fn first_even(values: &RefCell<Vec<i32>>) -> Option<i32> {
    if let Some(found) = values.borrow().iter().find(|value| **value % 2 == 0) {
        return Some(*found);
    }
    values.borrow_mut().push(0);
    None
}

pub fn main() {
    let counter = RefCell::new(Counter {
        hits: 0,
        name: "hits",
    });
    println!("{} {}", bump(&counter), bump(&counter));
    println!("{} {}", counter.borrow().name, counter.borrow().hits);
    counter.borrow_mut().hits = 10;
    println!("{}", counter.borrow().hits);

    let values = RefCell::new(Vec::new());
    grow(&values, 4);
    println!("{:?} {}", values.borrow(), total(&values));
    println!("{:?}", first_even(&values));
    {
        let mut guard = values.borrow_mut();
        guard.clear();
        guard.push(7);
        drop(guard);
        values.borrow_mut().push(9);
    }
    println!("{:?} {:?}", first_even(&values), values.borrow());
    println!(
        "{} {} {}",
        pick(&values, 0),
        pick(&values, 1),
        pick(&values, 2)
    );
    println!("{} {:?}", pick(&values, 0), values.borrow());

    let number = RefCell::new(5);
    *number.borrow_mut() += 1;
    {
        let mut scalar = number.borrow_mut();
        *scalar *= 2;
    }
    println!("{}", number.borrow());
    let previous = number.replace(40);
    println!("{previous} {}", number.into_inner());
}
