//! A trait object a lock, a cell's borrow or a `ManuallyDrop` holds: a `Mutex` and an `RwLock` of
//! one behind a box and an `Arc`, read, written and taken by a guard, poisoned by a panic, and
//! tried while taken; a `dyn Iterator` stepped through each lock's guard; a `Ref`, a `RefMut`, a
//! `Weak` and a `Cell` of one; and a `ManuallyDrop` of one, whose value nothing drops.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::mem::ManuallyDrop;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock, TryLockError};

pub trait Speak {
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
    borrowed();
    locked();
    poisoned();
    iterators();
    undropped();
    println!("end");
}
