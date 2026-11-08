//! Covers: fixtures::held_trait_objects, fixtures::generic_trait_objects,
//! fixtures::locked_trait_objects.
//! A trait object held in a struct of the crate's, unsized through it (and through a struct it
//! nests), behind a box, a reference and a shared pointer, its other fields beside it, a struct
//! with its own `Drop` among them; `dyn Error` and `dyn Future` handed to generic code; and
//! objects of a trait generic over types, `dyn Convert<u64>` and `dyn Convert<u8>` of different
//! vtables, and one with both a type parameter and an associated type. A trait object a lock, a
//! cell's borrow or a `ManuallyDrop` holds: read, written, poisoned and tried through each lock's
//! guard, a `dyn Iterator` stepped through one, a `Ref`, a `RefMut`, a `Weak` and a `Cell` of
//! one, and a `ManuallyDrop` of one, whose value nothing drops.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::error::Error;
use std::future::Future;
use std::mem::ManuallyDrop;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock, TryLockError};
use std::task::{Context, Poll, Waker};

use crate::kit::Loud;

trait Show {
    fn show(&self) -> String;
}

impl Show for u8 {
    fn show(&self) -> String {
        format!("u8 {self}")
    }
}

impl Show for Loud {
    fn show(&self) -> String {
        self.0.to_uppercase()
    }
}

pub struct Wrap<T: ?Sized>(pub T);

pub struct DroppingWrap<T: ?Sized> {
    pub label: &'static str,
    pub value: T,
}

impl<T: ?Sized> Drop for DroppingWrap<T> {
    fn drop(&mut self) {
        println!("drop wrapper {}", self.label);
    }
}

pub struct Labelled<T: ?Sized> {
    pub label: String,
    pub count: u32,
    pub value: T,
}

pub struct Outer<T: ?Sized> {
    pub tag: u8,
    pub inner: Wrap<T>,
}

fn reported<E: Error + ?Sized>(error: &E) -> String {
    format!("failed: {error}")
}

fn polled<F: Future<Output = u8> + ?Sized>(future: Pin<&mut F>) -> Option<u8> {
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

fn keep_future(_future: &dyn Future<Output = u8>) {}

struct Immediate(u8);

impl Future for Immediate {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u8> {
        Poll::Ready(self.get_mut().0)
    }
}

fn described(labelled: &Labelled<dyn Show>) -> String {
    format!(
        "{} x{}: {}",
        labelled.label,
        labelled.count,
        labelled.value.show()
    )
}

fn shown_twice<T: Show + ?Sized>(first: &T, second: &T) -> String {
    format!("{} and {}", first.show(), second.show())
}

fn held() {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    let loud: Box<Wrap<dyn Show>> = Box::new(Wrap(Loud("boxed")));
    println!("{} {}", shown.0.show(), loud.0.show());
    drop(loud);
    let dropping: Box<DroppingWrap<dyn Show>> = Box::new(DroppingWrap {
        label: "owned",
        value: Loud("wrapped"),
    });
    println!("{} {}", dropping.label, dropping.value.show());
    drop(dropping);
    let borrowed = Wrap(7u8);
    let viewed: &Wrap<dyn Show> = &borrowed;
    let passed = Wrap(Loud("passed"));
    println!(
        "{} {}",
        viewed.0.show(),
        shown_twice::<dyn Show>(&viewed.0, &passed.0)
    );
    drop(passed);
    let mut labelled: Box<Labelled<dyn Show>> = Box::new(Labelled {
        label: String::from("first"),
        count: 1,
        value: Loud("labelled"),
    });
    labelled.count += 1;
    labelled.label.push('!');
    println!("{}", described(&labelled));
    let shared: Rc<Wrap<dyn Show>> = Rc::new(Wrap(Loud("shared")));
    let again = Rc::clone(&shared);
    println!("{} {}", shared.0.show(), Rc::strong_count(&again));
    drop(shared);
    println!("one left");
    drop(again);
    let shows: Vec<Box<Wrap<dyn Show>>> = vec![Box::new(Wrap(2u8)), Box::new(Wrap(Loud("listed")))];
    for each in &shows {
        println!("{}", each.0.show());
    }
    let mut outer: Box<Outer<dyn Show>> = Box::new(Outer {
        tag: 9,
        inner: Wrap(Loud("nested")),
    });
    outer.tag += 1;
    println!("{} {}", outer.tag, outer.inner.0.show());
    drop(outer);
    let failure: Box<dyn Error> = "broken".into();
    let mut pending: Pin<Box<dyn Future<Output = u8>>> = Box::pin(async { 4 });
    println!(
        "{} {:?}",
        reported(failure.as_ref()),
        polled(pending.as_mut())
    );
    let mut immediate = Immediate(6);
    let borrowed_future: &mut dyn Future<Output = u8> = &mut immediate;
    println!(
        "{:?}",
        polled(unsafe { Pin::new_unchecked(borrowed_future) })
    );
    keep_future(&Immediate(5));
}

trait Convert<T> {
    fn convert(&self) -> T;

    fn name(&self) -> String {
        String::from("convert")
    }

    fn pair(&self) -> (T, T) {
        (self.convert(), self.convert())
    }
}

trait Keyed<K> {
    type Value;

    fn get(&self, key: K) -> Self::Value;
}

struct Seven;

impl Convert<u64> for Seven {
    fn convert(&self) -> u64 {
        7
    }
}

impl Convert<u8> for Seven {
    fn convert(&self) -> u8 {
        8
    }

    fn name(&self) -> String {
        String::from("byte")
    }
}

impl Convert<String> for Loud {
    fn convert(&self) -> String {
        format!("<{}>", self.0)
    }
}

struct Table {
    offset: u32,
}

impl Keyed<u32> for Table {
    type Value = String;

    fn get(&self, key: u32) -> String {
        format!("row {}", key + self.offset)
    }
}

fn wide(value: &dyn Convert<u64>) -> u64 {
    value.convert()
}

fn narrow(value: Box<dyn Convert<u8>>) -> u8 {
    value.convert()
}

fn through<C: Convert<u64> + ?Sized>(value: &C) -> u64 {
    value.convert() + 1
}

fn lookup<K: Copy, T: Keyed<K> + ?Sized>(table: &T, key: K) -> T::Value {
    table.get(key)
}

fn generic_objects() {
    println!("{} {}", wide(&Seven), narrow(Box::new(Seven)));
    let objects: Vec<Box<dyn Convert<u64>>> = vec![Box::new(Seven), Box::new(Seven)];
    for item in &objects {
        println!("{} {} {:?}", item.name(), item.convert(), item.pair());
    }
    let narrow_ref: &dyn Convert<u8> = &Seven;
    println!(
        "{} {} {:?} {}",
        narrow_ref.name(),
        narrow_ref.convert(),
        narrow_ref.pair(),
        through(objects[0].as_ref())
    );
    let labels: Vec<Box<dyn Convert<String>>> =
        vec![Box::new(Loud("label a")), Box::new(Loud("label b"))];
    for label in &labels {
        let (first, second) = label.pair();
        println!("{} {first} {second}", label.convert());
    }
    let table: Box<dyn Keyed<u32, Value = String>> = Box::new(Table { offset: 10 });
    println!("{} {}", table.get(1), lookup(table.as_ref(), 5));
}

trait Speak {
    fn speak(&self) -> String;
    fn rename(&mut self, name: &'static str);
}

struct Dog {
    name: &'static str,
    barks: u8,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{} says woof x{}", self.name, self.barks)
    }

    fn rename(&mut self, name: &'static str) {
        self.name = name;
        self.barks = self.barks.saturating_add(1);
    }
}

impl Drop for Dog {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn locked() {
    let mut boxed: Box<Mutex<dyn Speak>> = Box::new(Mutex::new(Dog {
        name: "rex",
        barks: 1,
    }));
    println!("{}", boxed.lock().unwrap().speak());
    boxed.lock().unwrap().rename("max");
    println!("{}", boxed.lock().unwrap().speak());
    match boxed.get_mut() {
        Ok(dog) => dog.rename("ace"),
        Err(_) => println!("poisoned"),
    }
    println!("{} {}", boxed.lock().unwrap().speak(), boxed.is_poisoned());
    let shared: Arc<RwLock<dyn Speak + Send + Sync>> = Arc::new(RwLock::new(Dog {
        name: "fido",
        barks: 2,
    }));
    let other = Arc::clone(&shared);
    {
        let first = shared.read().unwrap();
        let second = other.read().unwrap();
        println!("{} / {}", first.speak(), second.speak());
    }
    other.write().unwrap().rename("odie");
    println!(
        "{} {}",
        shared.read().unwrap().speak(),
        Arc::strong_count(&shared)
    );
}

fn poisoned() {
    let shared: Arc<Mutex<dyn Speak + Send>> = Arc::new(Mutex::new(Dog {
        name: "spot",
        barks: 3,
    }));
    {
        let held = shared.lock().unwrap();
        match shared.try_lock() {
            Ok(_) => println!("taken twice"),
            Err(TryLockError::WouldBlock) => println!("would block: {}", held.speak()),
            Err(TryLockError::Poisoned(_)) => println!("poisoned early"),
        }
    }
    let poisoning = Arc::clone(&shared);
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let mut guard = poisoning.lock().unwrap();
        guard.rename("lassie");
        panic!("poisoned while held");
    }));
    println!(
        "caught {} poisoned {}",
        caught.is_err(),
        shared.is_poisoned()
    );
    match shared.lock() {
        Ok(guard) => println!("not poisoned: {}", guard.speak()),
        Err(poison) => println!("into_inner: {}", poison.into_inner().speak()),
    }
    match shared.try_lock() {
        Ok(_) => println!("tried and taken"),
        Err(TryLockError::WouldBlock) => println!("would block"),
        Err(TryLockError::Poisoned(poison)) => {
            println!("try poisoned: {}", poison.get_ref().speak());
        }
    }
    let locks: Arc<RwLock<dyn Speak + Send + Sync>> = Arc::new(RwLock::new(Dog {
        name: "bolt",
        barks: 4,
    }));
    let writer = Arc::clone(&locks);
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let _guard = writer.write().unwrap();
        panic!("poisoned while written");
    }));
    println!(
        "caught {} poisoned {}",
        caught.is_err(),
        locks.is_poisoned()
    );
    match locks.read() {
        Ok(guard) => println!("read: {}", guard.speak()),
        Err(poison) => println!("read poisoned: {}", poison.into_inner().speak()),
    }
}

fn iterators() {
    let boxed: Box<Mutex<dyn Iterator<Item = u8>>> =
        Box::new(Mutex::new([1_u8, 2, 3, 4].into_iter()));
    let first = boxed.lock().unwrap().next();
    let rest: Vec<u8> = {
        let mut guard = boxed.lock().unwrap();
        let stepped: &mut dyn Iterator<Item = u8> = &mut *guard;
        stepped.map(|value| value * 10).collect()
    };
    println!("{first:?} {rest:?} {:?}", boxed.lock().unwrap().next());
    let shared: Arc<Mutex<dyn Iterator<Item = u8> + Send>> =
        Arc::new(Mutex::new((5_u8..9).filter(|value| value % 2 == 1)));
    let other = Arc::clone(&shared);
    let from_shared = shared.lock().unwrap().next();
    let from_other = other.lock().unwrap().next();
    println!("{from_shared:?} {from_other:?}");
    println!("{:?}", shared.lock().unwrap().size_hint());
    let written: Box<RwLock<dyn DoubleEndedIterator<Item = char>>> =
        Box::new(RwLock::new("abc".chars()));
    let back = written.write().unwrap().next_back();
    let front = written.write().unwrap().next();
    let middle = written.write().unwrap().next();
    println!("{back:?} {front:?} {middle:?}");
}

fn undropped() {
    let manual: Box<ManuallyDrop<dyn Speak>> = Box::new(ManuallyDrop::new(Dog {
        name: "ghost",
        barks: 5,
    }));
    println!("{}", manual.speak());
    drop(manual);
    println!("ghost stays undropped");
    let counted: Arc<ManuallyDrop<dyn Speak + Send + Sync>> = Arc::new(ManuallyDrop::new(Dog {
        name: "shade",
        barks: 6,
    }));
    let other = Arc::clone(&counted);
    drop(counted);
    println!("{}", other.speak());
    drop(other);
    let iterated: Box<ManuallyDrop<dyn Iterator<Item = u8>>> =
        Box::new(ManuallyDrop::new([7_u8, 8].into_iter()));
    let mut iterated = iterated;
    println!("{:?} {:?}", iterated.next(), iterated.next());
}

fn borrowed() {
    let cell = RefCell::new(Dog {
        name: "toby",
        barks: 7,
    });
    {
        let shared: Ref<dyn Speak> = cell.borrow();
        let again = Ref::clone(&shared);
        println!("{} {}", shared.speak(), again.speak());
        println!("borrowed mutably: {}", cell.try_borrow_mut().is_err());
    }
    {
        let mut exclusive: RefMut<dyn Speak> = cell.borrow_mut();
        exclusive.rename("rover");
        println!("{} {}", exclusive.speak(), cell.try_borrow().is_err());
    }
    println!("{}", cell.borrow().speak());
    let counted = Rc::new(Dog {
        name: "pip",
        barks: 8,
    });
    let downgraded: Weak<Dog> = Rc::downgrade(&counted);
    let weak: Weak<dyn Speak> = downgraded;
    println!("{:?}", weak.upgrade().map(|dog| dog.speak()));
    drop(counted);
    println!("{:?}", weak.upgrade().map(|dog| dog.speak()));
    let mut celled: Box<Cell<dyn Speak>> = Box::new(Cell::new(Dog {
        name: "kit",
        barks: 9,
    }));
    celled.get_mut().rename("kat");
    println!("{}", celled.get_mut().speak());
    let steps = RefCell::new([1_u8, 2, 3].into_iter());
    let mut stepping: RefMut<dyn Iterator<Item = u8>> = steps.borrow_mut();
    println!("{:?} {:?}", stepping.next(), stepping.size_hint());
}

pub fn main() {
    held();
    generic_objects();
    borrowed();
    locked();
    poisoned();
    iterators();
    undropped();
    println!("end");
}
