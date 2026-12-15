//! Covers: fixtures::held_object_generics.
//! Generic code over what holds a trait object: a struct, a shared pointer, a cell, a lock and a
//! guard of one, each read, written, counted, returned and dropped where the code knows the value
//! only as a type parameter that may be unsized.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::fmt::{self, Debug, Display};
use std::ops::{Deref, DerefMut};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

pub trait Show {
    fn show(&self) -> String;

    fn grow(&mut self, by: u32);

    fn shared(self: Rc<Self>) -> String;
}

impl Show for u32 {
    fn show(&self) -> String {
        format!("u32 {self}")
    }

    fn grow(&mut self, by: u32) {
        *self += by;
    }

    fn shared(self: Rc<Self>) -> String {
        format!("shared u32 {self} of {}", Rc::strong_count(&self))
    }
}

pub struct Loud {
    name: String,
    count: u32,
}

impl Loud {
    fn new(name: &str) -> Loud {
        Loud {
            name: name.to_owned(),
            count: 0,
        }
    }
}

impl Show for Loud {
    fn show(&self) -> String {
        format!("{} x{}", self.name, self.count)
    }

    fn grow(&mut self, by: u32) {
        self.count += by;
    }

    fn shared(self: Rc<Self>) -> String {
        format!("shared {} of {}", self.name, Rc::strong_count(&self))
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

pub struct Wrap<T: ?Sized> {
    pub label: String,
    pub turns: u32,
    pub value: T,
}

impl<T> Wrap<T> {
    fn new(label: &str, value: T) -> Wrap<T> {
        Wrap {
            label: label.to_owned(),
            turns: 0,
            value,
        }
    }
}

impl<T: Show + ?Sized> Wrap<T> {
    fn describe(&self) -> String {
        format!("{} {}: {}", self.label, self.turns, self.value.show())
    }

    fn turn(&mut self) -> &mut Self {
        self.turns += 1;
        self.value.grow(self.turns);
        self
    }

    fn held(&self) -> &T {
        &self.value
    }
}

impl<T: Show + ?Sized> Display for Wrap<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.describe())
    }
}

impl<T: ?Sized> Deref for Wrap<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: ?Sized> DerefMut for Wrap<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

pub struct Outer<T: ?Sized> {
    tag: u8,
    inner: Wrap<T>,
}

/// A destructor of a bound, which runs with the impl of the value the object was made of.
pub struct Farewell<T: Show + ?Sized> {
    said: Cell<u32>,
    value: T,
}

impl<T: Show + ?Sized> Drop for Farewell<T> {
    fn drop(&mut self) {
        self.said.set(self.said.get() + 1);
        self.value.grow(100);
        println!("farewell {} {}", self.said.get(), self.value.show());
    }
}

fn inside<T: Show + ?Sized>(wrapped: &Wrap<T>) -> String {
    wrapped.value.show()
}

fn same<T: ?Sized>(wrapped: &Wrap<T>) -> &Wrap<T> {
    wrapped
}

fn grown<T: Show + ?Sized>(wrapped: &mut Wrap<T>) -> &mut T {
    wrapped.label.push('!');
    wrapped.value.grow(5);
    &mut wrapped.value
}

fn outer_label<T: Show + ?Sized>(outer: &Outer<T>) -> String {
    format!("{} {}", outer.tag, outer.inner.describe())
}

fn displayed<T: Display + ?Sized>(value: &T) -> String {
    format!("{value}")
}

fn counted<T: Show + ?Sized>(value: &Rc<T>) -> (Rc<T>, usize) {
    let again = Rc::clone(value);
    let count = Rc::strong_count(&again);
    (again, count)
}

fn first<T: Show + ?Sized>(values: &[Rc<T>]) -> Option<String> {
    values.first().map(|value| value.show())
}

fn pushed<T: ?Sized>(values: &mut Vec<Rc<T>>, value: &Rc<T>) -> bool {
    values.push(Rc::clone(value));
    values.iter().all(|held| Rc::ptr_eq(held, value))
}

fn remembered<T: ?Sized>(value: &Rc<T>) -> Weak<T> {
    Rc::downgrade(value)
}

fn borrowed<T: Show + ?Sized>(cell: &RefCell<T>) -> String {
    cell.borrow_mut().grow(2);
    let held: Ref<'_, T> = cell.borrow();
    format!("{} {}", held.show(), cell.try_borrow_mut().is_err())
}

fn lent<T: ?Sized>(cell: &RefCell<T>) -> RefMut<'_, T> {
    cell.borrow_mut()
}

fn locked<T: Show + ?Sized>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    let mut guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
    guard.grow(3);
    guard
}

fn read<T: Show + ?Sized>(lock: &RwLock<T>) -> String {
    lock.write().unwrap_or_else(PoisonError::into_inner).grow(4);
    let guard = lock.read().unwrap_or_else(PoisonError::into_inner);
    format!("{} {}", guard.show(), lock.try_write().is_err())
}

fn debugged<T: Debug + ?Sized>(value: &T) -> String {
    format!("{value:?}")
}

fn called<T: Show + ?Sized>(value: Rc<T>) -> String {
    value.shared()
}

fn structs() {
    let mut wrapped = Wrap::new("number", 1u32);
    let viewed: &mut Wrap<dyn Show> = &mut wrapped;
    println!("{} {}", inside(viewed), viewed.turn().describe());
    println!("{}", same(viewed).held().show());
    grown(viewed).grow(1);
    println!("{} {}", displayed(viewed), viewed.show());
    viewed.grow(1);
    println!("{} {} {}", wrapped.label, wrapped.turns, wrapped.value);

    let mut boxed: Box<Wrap<dyn Show>> = Box::new(Wrap::new("boxed", Loud::new("loud")));
    boxed.turn().turn();
    println!("{}", boxed.describe());
    let outer: Box<Outer<dyn Show>> = Box::new(Outer {
        tag: 7,
        inner: Wrap::new("inner", Loud::new("nested")),
    });
    println!("{}", outer_label(&outer));
    drop(outer);
    let shared: Rc<Wrap<dyn Show>> = Rc::new(Wrap::new("shared", 9u32));
    let (again, count) = {
        let again = Rc::clone(&shared);
        let count = Rc::strong_count(&again);
        (again, count)
    };
    println!("{} {count} {}", inside(&again), Rc::ptr_eq(&shared, &again));
}

fn destructors() {
    let farewell: Box<Farewell<dyn Show>> = Box::new(Farewell {
        said: Cell::new(0),
        value: Loud::new("leaving"),
    });
    println!("{}", farewell.value.show());
    drop(farewell);
    let shared: Rc<Farewell<dyn Show>> = Rc::new(Farewell {
        said: Cell::new(4),
        value: 1u32,
    });
    let kept = Rc::clone(&shared);
    drop(shared);
    println!("kept {}", kept.value.show());
}

fn pointers() {
    let number = Rc::new(5u32);
    let shown: Rc<dyn Show> = number.clone();
    let (again, count) = counted(&shown);
    println!("{count} {} {}", again.show(), Rc::ptr_eq(&again, &shown));
    println!("{:?}", first(&[again, Rc::new(Loud::new("second"))]));
    let mut values = Vec::new();
    println!(
        "{} {}",
        pushed(&mut values, &shown),
        pushed(&mut values, &shown)
    );
    println!("{}", Rc::strong_count(&number));
    drop(values);
    let weak = remembered(&shown);
    println!("{} {}", Rc::strong_count(&number), Rc::weak_count(&number));
    println!("{}", called(shown));
    println!("{:?}", weak.upgrade().map(|value| value.show()));
    drop(number);
    println!("{}", weak.upgrade().is_none());
    println!("{}", called::<dyn Show>(Rc::new(Loud::new("last"))));
    let mut unique: Rc<dyn Show> = Rc::new(10u32);
    if let Some(value) = Rc::get_mut(&mut unique) {
        value.grow(1);
    }
    println!("{}", unique.show());
}

fn cells() {
    let number = Rc::new(RefCell::new(1u32));
    let shown: Rc<RefCell<dyn Show>> = number.clone();
    println!("{}", borrowed(&*shown));
    number.replace(20);
    println!("{}", borrowed(&*shown));
    {
        let mut guard = lent(&*shown);
        guard.grow(1);
        println!("{} {}", guard.show(), number.try_borrow().is_err());
    }
    println!("{:?}", number);
    let mapped: Ref<'_, dyn Show> = Ref::map(number.borrow(), |value| value as &dyn Show);
    println!("{} {}", mapped.show(), number.try_borrow_mut().is_err());
    drop(mapped);
    let unsized_guard: RefMut<'_, dyn Show> = number.borrow_mut();
    println!("{} {}", unsized_guard.show(), number.try_borrow().is_err());
    drop(unsized_guard);
    println!("{}", number.try_borrow().is_ok());

    let nested: Rc<RefCell<Wrap<dyn Show>>> =
        Rc::new(RefCell::new(Wrap::new("cell", Loud::new("deep"))));
    nested.borrow_mut().turn();
    println!("{}", nested.borrow().describe());

    let lock: Arc<Mutex<dyn Show>> = Arc::new(Mutex::new(Loud::new("locked")));
    let guard = locked(&*lock);
    println!("{} {}", guard.show(), lock.try_lock().is_err());
    drop(guard);
    println!("{}", lock.try_lock().is_ok());
    let shared: Box<RwLock<dyn Show>> = Box::new(RwLock::new(3u32));
    println!("{}", read(&*shared));

    let debug: Rc<RefCell<dyn Debug>> = Rc::new(RefCell::new(vec![1, 2]));
    println!("{} {}", debugged(&debug), debugged(&*debug));
    let held: RefCell<Rc<dyn Debug>> = RefCell::new(Rc::new("text"));
    println!("{}", debugged(&held));
}

pub fn main() {
    structs();
    println!("--");
    destructors();
    println!("--");
    pointers();
    println!("--");
    cells();
}
