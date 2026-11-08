//! Covers: fixtures::drop_containers, fixtures::drop_trait_objects,
//! fixtures::generic_callable_drops, fixtures::trait_default_generic_drop.
//! What holds a value drops it: a tuple, an option, a result, a box, a vector, an array, a cell,
//! a shared pointer with its last owner (a weak one keeps nothing alive), a boxed trait object
//! whatever its concrete type, and a generic holder of a closure, run, ignored or dropped.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::kit::{Loud, made};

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

trait Shape {
    fn area(&self) -> u32;
    fn name(&self) -> &'static str;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn name(&self) -> &'static str {
        "square"
    }
}

impl Shape for Loud {
    fn area(&self) -> u32 {
        3
    }

    fn name(&self) -> &'static str {
        self.0
    }
}

fn boxed(loud: bool, name: &'static str) -> Box<dyn Shape> {
    if loud {
        Box::new(Loud(name))
    } else {
        Box::new(Square(4))
    }
}

fn describe(shape: &dyn Shape) -> u32 {
    println!("{} has area {}", shape.name(), shape.area());
    shape.area()
}

struct Holder<Call: FnOnce()>(Call);

impl<Call: FnOnce()> Holder<Call> {
    fn run(self) {
        (self.0)();
    }

    fn ignore(self) {
        println!("ignored holder");
    }
}

/// A destructor that runs the closure it holds.
struct DroppingHolder<Call: FnOnce()>(Option<Call>);

impl<Call: FnOnce()> Drop for DroppingHolder<Call> {
    fn drop(&mut self) {
        println!("dropping holder");
        if let Some(call) = self.0.take() {
            call();
        }
    }
}

/// A trait default drops a value of the trait's parameter through the implementation.
trait Run<Item> {
    fn run(item: Item, panic_first: bool) {
        println!("run");
        if panic_first {
            panic!("default panics");
        }
        drop(item);
        println!("done");
    }
}

impl<Item> Run<Item> for () {}

fn shapes() {
    let pair = (made("left"), 7, made("right"));
    let maybe = Some(made("some"));
    let nothing: Option<Loud> = None;
    let outcome: Result<Loud, Loud> = Err(made("error"));
    let boxed_value = Box::new(made("boxed"));
    let items: Vec<Loud> = (0..2).map(|_| made("element")).collect();
    let array = [made("array x"), made("array y")];
    let cell = RefCell::new(made("in cell"));
    println!(
        "{} {} {} {} {} {} {} {}",
        pair.1,
        maybe.is_some(),
        nothing.is_none(),
        outcome.is_err(),
        boxed_value.0,
        items.len(),
        array.len(),
        cell.borrow().0
    );
}

fn counts() {
    let shared = Rc::new(made("shared"));
    {
        let second = Rc::clone(&shared);
        println!("strong {} {}", Rc::strong_count(&second), second.0);
    }
    let weak = Rc::downgrade(&shared);
    println!(
        "weak {} {}",
        Rc::weak_count(&shared),
        weak.upgrade().is_some()
    );
    drop(shared);
    println!("after drop {}", weak.upgrade().is_none());
    let leaf = Rc::new(Node {
        name: "leaf",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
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
        "counts {} {} {} {} {}",
        Rc::strong_count(&branch),
        Rc::weak_count(&branch),
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
        branch.children.borrow().len()
    );
}

fn objects() {
    let first = boxed(true, "first object");
    let second = boxed(false, "second object");
    println!("{}", describe(first.as_ref()) + describe(second.as_ref()));
    let borrowed = Loud("borrowed object");
    println!("{}", describe(&borrowed));
    let consumed = boxed(true, "consumed object");
    println!("consuming {} {}", consumed.name(), consumed.area());
    drop(consumed);
    let shapes = [boxed(true, "object in array"), boxed(false, "plain")];
    println!("{}", shapes.len());
    let mut slot = boxed(true, "old object");
    println!("slot {}", slot.name());
    slot = boxed(true, "new object");
    println!("slot {}", slot.name());
}

fn callables() {
    let normal = Loud("callable run");
    Holder(move || drop(normal)).run();
    let ignored = Loud("callable ignored");
    Holder(move || drop(ignored)).ignore();
    let dropped = Loud("callable destructor");
    drop(DroppingHolder(Some(move || drop(dropped))));
    <() as Run<Loud>>::run(Loud("default normal"), false);
}

pub fn main() {
    shapes();
    counts();
    objects();
    callables();
    println!("end");
}

pub fn panic_case_callable_run() {
    let loud = Loud("panic");
    Holder(move || {
        let _held = loud;
        panic!("generic callable panic");
    })
    .run();
}

pub fn panic_case_callable_holder() {
    let loud = Loud("holder panic");
    let _holder = Holder(move || drop(loud));
    panic!("generic holder panic");
}

pub fn panic_case_callable_destructor() {
    let loud = Loud("destructor panic");
    let _holder = DroppingHolder(Some(move || drop(loud)));
    panic!("generic destructor panic");
}

pub fn panic_case_trait_default() {
    <() as Run<Loud>>::run(Loud("default panic"), true);
}
