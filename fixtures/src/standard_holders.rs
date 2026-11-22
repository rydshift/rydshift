//! Closures generic code is handed and gives back inside the standard library's pointers, cells,
//! locks, boxes, ranges, results and collections; inside an iterator or a function behind a trait
//! object; and inside what threads and channels hand each other: a join handle, a channel's ends,
//! a failed send and a lock's poison. Each drop runs once, where Rust's does.

use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, LinkedList};
use std::mem::ManuallyDrop;
use std::ops::{Range, RangeTo};
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::thread::{self, JoinHandle};

struct Noisy(i32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Copy + Send + 'static {
    move || base + by
}

fn noisy(label: i32) -> impl Fn() -> i32 {
    let held = Noisy(label);
    move || held.0
}

fn shared_call<F: Fn() -> i32>(shared: Arc<F>) -> (i32, usize) {
    (shared(), Arc::strong_count(&shared))
}

fn shared_back<F: Fn() -> i32>(function: F) -> Arc<F> {
    Arc::new(function)
}

fn replaced_in_cell<F: Fn() -> i32>(cell: &Rc<RefCell<F>>, with: F) -> i32 {
    let before = (cell.borrow())();
    *cell.borrow_mut() = with;
    before + Rc::strong_count(cell) as i32
}

fn upgraded<F: Fn() -> i32>(weak: &Weak<F>) -> Option<i32> {
    weak.upgrade().map(|function| function())
}

fn swapped<F: Fn() -> i32 + Copy>(cell: &Cell<F>, with: F) -> i32 {
    cell.replace(with)()
}

fn initialized<F: Fn() -> i32>(cell: &OnceCell<F>, function: F) -> i32 {
    cell.get_or_init(|| function)()
}

fn pointers() {
    let base = 10;
    let shared = Arc::new(noisy(1));
    let other = Arc::clone(&shared);
    println!("{:?}", shared_call(shared));
    println!("{}", other());
    drop(other);
    let back = shared_back(offset(base, 2));
    let again = Arc::clone(&back);
    println!("{} {}", back(), Arc::strong_count(&again));
    let cell = Rc::new(RefCell::new(offset(base, 3)));
    println!("{}", replaced_in_cell(&cell, offset(base, 4)));
    println!("{}", (cell.borrow())());
    let strong = Rc::new(offset(base, 5));
    let weak = Rc::downgrade(&strong);
    println!("{:?}", upgraded(&weak));
    drop(strong);
    println!("{:?}", upgraded(&weak));
    let copied = Cell::new(offset(base, 6));
    println!("{} {}", swapped(&copied, offset(base, 7)), copied.get()());
    let once = OnceCell::new();
    println!("{}", initialized(&once, offset(base, 8)));
    println!("{}", initialized(&once, offset(base, 9)));
}

fn locked<F: Fn() -> i32>(lock: &Mutex<F>, with: F) -> i32 {
    let mut guard = lock.lock().unwrap();
    let before = (*guard)();
    *guard = with;
    before
}

fn read_both<F: Fn() -> i32>(lock: RwLock<F>) -> i32 {
    let first = (lock.read().unwrap())();
    first + (lock.into_inner().unwrap())()
}

fn poisoned<F: Fn() -> i32>(error: PoisonError<F>) -> i32 {
    error.into_inner()()
}

fn kept_manually<F: Fn() -> i32>(held: ManuallyDrop<F>) -> i32 {
    (*held)()
}

fn asserted<F: Fn() -> i32>(held: AssertUnwindSafe<F>) -> i32 {
    (held.0)()
}

fn reversed<F: Fn() -> i32>(held: Reverse<F>) -> i32 {
    (held.0)()
}

fn locks() {
    let base = 20;
    let lock = Mutex::new(offset(base, 1));
    println!("{}", locked(&lock, offset(base, 2)));
    println!("{}", (lock.lock().unwrap())());
    println!("{}", read_both(RwLock::new(offset(base, 3))));
    println!("{}", poisoned(PoisonError::new(offset(base, 4))));
    println!("{}", kept_manually(ManuallyDrop::new(noisy(5))));
    println!("{}", asserted(AssertUnwindSafe(noisy(6))));
    println!("{}", reversed(Reverse(offset(base, 7))));
}

#[expect(
    clippy::boxed_local,
    reason = "a boxed slice crossing generic code is the case"
)]
fn boxed_slice<F: Fn() -> i32>(functions: Box<[F]>) -> i32 {
    functions.iter().map(|function| function()).sum()
}

fn boxed_back<F: Fn() -> i32 + Clone>(function: F) -> Box<[F]> {
    vec![function.clone(), function].into_boxed_slice()
}

fn pinned<F: Fn() -> i32>(function: Pin<Box<F>>) -> i32 {
    (*function)()
}

fn result_call<F: Fn() -> i32>(result: Result<F, String>) -> i32 {
    match result {
        Ok(function) => function(),
        Err(message) => message.len() as i32,
    }
}

fn result_back<F: Fn() -> i32>(function: F, ok: bool) -> Result<F, F> {
    if ok { Ok(function) } else { Err(function) }
}

fn range_both<F: Fn() -> i32>(range: Range<F>) -> i32 {
    (range.start)() * 100 + (range.end)()
}

fn range_end<F: Fn() -> i32>(range: RangeTo<F>) -> i32 {
    (range.end)()
}

fn listed<F: Fn() -> i32>(functions: LinkedList<F>) -> Vec<i32> {
    functions.iter().map(|function| function()).collect()
}

fn mapped_back<F: Fn() -> i32 + Clone>(function: F) -> BTreeMap<u8, F> {
    BTreeMap::from([(2, function.clone()), (1, function)])
}

fn hashed<F: Fn() -> i32>(functions: &HashMap<u8, F>) -> i32 {
    functions.get(&1).map_or(-1, |function| function())
}

fn holders() {
    let base = 30;
    println!(
        "{}",
        boxed_slice(vec![offset(base, 1), offset(base, 2)].into_boxed_slice())
    );
    let back = boxed_back(offset(base, 3));
    println!(
        "{:?}",
        back.iter().map(|function| function()).collect::<Vec<_>>()
    );
    println!("{}", pinned(Box::pin(noisy(4))));
    println!(
        "{} {}",
        result_call(Ok(offset(base, 5))),
        result_call::<fn() -> i32>(Err("four".to_owned()))
    );
    match result_back(offset(base, 6), false) {
        Ok(function) => println!("ok {}", function()),
        Err(function) => println!("err {}", function()),
    }
    println!("{}", range_both(offset(base, 7)..offset(base, 8)));
    println!("{}", range_end(..offset(base, 9)));
    println!(
        "{:?}",
        listed(LinkedList::from([offset(base, 1), offset(base, 2)]))
    );
    let ordered = mapped_back(offset(base, 3));
    println!(
        "{:?}",
        ordered
            .iter()
            .map(|(key, function)| (*key, function()))
            .collect::<Vec<_>>()
    );
    println!("{}", hashed(&HashMap::from([(1, offset(base, 4))])));
}

fn boxed_iterator<F: Fn() -> i32>(functions: Box<dyn Iterator<Item = F>>) -> i32 {
    functions.map(|function| function()).sum()
}

fn stepped_object<F: Fn() -> i32>(functions: &mut dyn Iterator<Item = F>) -> i32 {
    functions.next().map_or(-1, |function| function())
}

fn fed<F: Fn() -> i32>(sink: Box<dyn Fn(F) -> i32>, function: F) -> i32 {
    sink(function)
}

fn sink_of<F: Fn() -> i32>(scale: i32) -> Box<dyn Fn(F) -> i32> {
    Box::new(move |function: F| function() * scale)
}

fn objects() {
    let base = 40;
    println!(
        "{}",
        boxed_iterator(Box::new(vec![offset(base, 1), offset(base, 2)].into_iter()))
    );
    let mut functions = vec![noisy(3), noisy(4), noisy(5)].into_iter();
    println!("{}", stepped_object(&mut functions));
    println!(
        "{:?}",
        functions.map(|function| function()).collect::<Vec<_>>()
    );
    println!("{}", fed(sink_of(10), offset(base, 6)));
    let made = sink_of(3);
    println!("{}", made(offset(base, 7)));
}

fn joined<F: Fn() -> i32>(handle: JoinHandle<F>) -> i32 {
    handle.join().map_or(-1, |function| function())
}

fn spawned<F: Fn() -> i32 + Send + 'static>(function: F) -> JoinHandle<F> {
    thread::spawn(move || function)
}

fn send_all<F: Fn() -> i32>(sender: Sender<F>, functions: Vec<F>) {
    for function in functions {
        sender.send(function).unwrap();
    }
}

fn received<F: Fn() -> i32>(receiver: &Receiver<F>) -> Vec<i32> {
    receiver.iter().map(|function| function()).collect()
}

fn channel_of<F: Fn() -> i32>() -> (Sender<F>, Receiver<F>) {
    mpsc::channel()
}

fn send_failed<F: Fn() -> i32>(sender: &Sender<F>, function: F) -> i32 {
    match sender.send(function) {
        Ok(()) => 0,
        Err(SendError(function)) => function(),
    }
}

fn failed_back<F: Fn() -> i32>(sender: &Sender<F>, function: F) -> Option<SendError<F>> {
    sender.send(function).err()
}

fn threads() {
    let base = 50;
    println!("{}", joined(thread::spawn(move || offset(base, 1))));
    println!(
        "{}",
        spawned(offset(base, 2))
            .join()
            .map_or(-1, |function| function())
    );
    let (sender, receiver) = mpsc::channel();
    send_all(sender, vec![offset(base, 3), offset(base, 4)]);
    println!("{:?}", received(&receiver));
    let (sender, receiver) = channel_of();
    sender.send(offset(base, 5)).unwrap();
    println!("{}", receiver.recv().map_or(-1, |function| function()));
    drop(receiver);
    println!("{}", send_failed(&sender, offset(base, 6)));
    println!(
        "{:?}",
        failed_back(&sender, offset(base, 7)).map(|error| (error.0)())
    );
}

pub fn main() {
    pointers();
    locks();
    holders();
    objects();
    threads();
    println!("end");
}
