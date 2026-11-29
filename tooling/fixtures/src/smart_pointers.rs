use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}
impl List {
    pub fn sum(&self) -> i32 {
        match self {
            Self::Cons(value, rest) => value + rest.sum(),
            Self::Nil => 0,
        }
    }
}

#[derive(Debug)]
pub enum Expression {
    Value(i32),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}
impl Expression {
    pub fn eval(&self) -> i32 {
        match self {
            Self::Value(value) => *value,
            Self::Add(left, right) => left.eval() + right.eval(),
            Self::Multiply(left, right) => left.eval() * right.eval(),
        }
    }
}

pub struct Name(pub String);
impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

pub struct DropNote(pub &'static str);
impl Drop for DropNote {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub fn shared_mutation() -> (i32, i32) {
    let shared = Rc::new(RefCell::new(1));
    let clone = Rc::clone(&shared);
    *clone.borrow_mut() += 4;
    let value = *shared.borrow();
    (value, Rc::strong_count(&shared) as i32)
}

pub fn weak_lifecycle() -> (bool, bool) {
    let weak: Weak<i32>;
    let before;
    {
        let strong = Rc::new(7);
        weak = Rc::downgrade(&strong);
        before = weak.upgrade().is_some();
    }
    (before, weak.upgrade().is_some())
}

pub fn panic_case_refcell_double_borrow() {
    let value = RefCell::new(1);
    let _first = value.borrow_mut();
    let _second = value.borrow_mut();
}

pub fn scoped_drops() {
    let _first = DropNote("first");
    let _second = DropNote("second");
    {
        let _inner = DropNote("inner");
        println!("inside drop scope");
    }
    println!("leaving drop scope");
}

pub fn main() {
    for length in [0, 1, 3, 5] {
        let mut list = List::Nil;
        for value in (1..=length).rev() {
            list = List::Cons(value, Box::new(list));
        }
        println!("list sum {length} = {:?}", list.sum());
    }
    let expressions = [
        Expression::Value(4),
        Expression::Add(
            Box::new(Expression::Value(2)),
            Box::new(Expression::Value(3)),
        ),
        Expression::Multiply(
            Box::new(Expression::Add(
                Box::new(Expression::Value(1)),
                Box::new(Expression::Value(2)),
            )),
            Box::new(Expression::Value(4)),
        ),
    ];
    for expression in &expressions {
        println!("expression {expression:?} = {:?}", expression.eval());
    }
    for _iteration in 0..3 {
        println!("shared mutation = {:?}", shared_mutation());
    }
    let shared = Rc::new(10);
    println!("strong initial = {:?}", Rc::strong_count(&shared));
    let clone = Rc::clone(&shared);
    println!("strong cloned = {:?}", Rc::strong_count(&shared));
    drop(clone);
    println!("strong dropped = {:?}", Rc::strong_count(&shared));
    println!("weak lifecycle = {:?}", weak_lifecycle());
    let cell = Cell::new(3);
    println!("cell before = {:?}", cell.get());
    cell.set(8);
    println!("cell after = {:?}", cell.get());
    let borrowed = RefCell::new(vec![1, 2]);
    println!("refcell borrow = {:?}", borrowed.borrow());
    borrowed.borrow_mut().push(3);
    println!("refcell mutate = {:?}", borrowed.borrow());
    let boxed = Box::new(String::from("hello"));
    println!("box string len = {:?}", boxed.len());
    println!("box string starts = {:?}", boxed.starts_with('h'));
    let vector = Rc::new(vec![1, 2, 3]);
    println!("rc vec len = {:?}", vector.len());
    println!("rc vec contains = {:?}", vector.contains(&2));
    let name = Name("Rydshift".to_string());
    println!("user deref len = {:?}", name.len());
    println!("user deref uppercase = {:?}", name.to_uppercase());
    for value in 0..12 {
        let boxed_value = Box::new(value);
        println!("boxed value {value} = {:?}", *boxed_value);
    }
    scoped_drops();
}
