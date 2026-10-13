//! Drops through the standard containers: a tuple, an option, a result, a box, a vector, an
//! array and a cell drop what they hold; a shared pointer counts its owners and drops its value
//! with the last one; a weak pointer does not keep it alive.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop node {}", self.name);
    }
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn several(count: usize) -> Vec<Noisy> {
    let mut items = Vec::new();
    for _ in 0..count {
        items.push(make("element"));
    }
    items
}

fn shapes() {
    let pair = (make("left"), 7, make("right"));
    println!("pair {} {} {}", pair.0.0, pair.1, pair.2.0);
    let maybe = Some(make("some"));
    let nothing: Option<Noisy> = None;
    println!("{} {}", maybe.is_some(), nothing.is_none());
    let outcome: Result<Noisy, Noisy> = Err(make("error"));
    println!("{}", outcome.is_err());
    let boxed = Box::new(make("boxed"));
    println!("boxed {}", boxed.0);
    let items = several(2);
    println!("items {}", items.len());
    let array = [make("x"), make("y")];
    println!("array {}", array.len());
    let cell = RefCell::new(make("in cell"));
    println!("cell {}", cell.borrow().0);
}

fn counts() {
    let shared = Rc::new(make("shared"));
    println!("strong {}", Rc::strong_count(&shared));
    {
        let second = Rc::clone(&shared);
        println!("strong {} {}", Rc::strong_count(&second), second.0);
    }
    println!("strong {}", Rc::strong_count(&shared));
    let weak = Rc::downgrade(&shared);
    println!(
        "weak {} {}",
        Rc::weak_count(&shared),
        weak.upgrade().is_some()
    );
    drop(shared);
    println!("after drop {}", weak.upgrade().is_none());
}

fn tree() {
    let leaf = Rc::new(Node {
        name: "leaf",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    println!("leaf parent {}", leaf.parent.borrow().upgrade().is_none());
    let branch = Rc::new(Node {
        name: "branch",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!(
        "leaf parent {:?}",
        leaf.parent.borrow().upgrade().map(|parent| parent.name)
    );
    println!(
        "counts {} {} {} {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf)
    );
    println!("children {}", branch.children.borrow().len());
}

pub fn main() {
    shapes();
    println!("---");
    counts();
    println!("---");
    tree();
    println!("end");
}
