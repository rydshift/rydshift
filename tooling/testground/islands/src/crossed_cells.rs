//! Covers: fixtures_islands::island_cells.
//! Cells and shared allocations an island function takes: a `Cell` and a `RefCell` by value and
//! behind a shared borrow, whose writes both sides see, also while the program borrows the cell or
//! an island calls back; shared allocations of cells, of other shared allocations and of slices
//! with destructors; weak references, cycles of them; and values given back with all of these.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};
use std::sync::{self, Arc};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// Says what it holds when it is dropped.
#[derive(Debug)]
pub struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

#[derive(Debug)]
pub struct Counters {
    hits: Cell<u32>,
    names: RefCell<Vec<String>>,
    limit: u32,
}

#[derive(Debug)]
pub enum Gauge {
    Fixed(u32),
    Moving(Cell<i64>),
    Named { log: RefCell<String> },
}

/// A tree whose parts point at their parents.
#[derive(Debug)]
pub struct Node {
    name: String,
    children: RefCell<Vec<Rc<Node>>>,
    parent: RefCell<Weak<Node>>,
}

pub trait Watch {
    fn seen(&self, cell: &Cell<u32>, log: &RefCell<String>) -> u32;
}

pub struct Watcher(u32);

impl Watch for Watcher {
    fn seen(&self, cell: &Cell<u32>, log: &RefCell<String>) -> u32 {
        cell.set(cell.get() + self.0);
        log.borrow_mut().push_str(" watched");
        cell.get()
    }
}

pub fn doubled(cell: Cell<u32>) -> Cell<u32> {
    set_aside!();
    cell.set(cell.get() * 2);
    cell
}

pub fn pushed(cell: RefCell<Vec<u8>>) -> RefCell<Vec<u8>> {
    set_aside!();
    cell.borrow_mut().push(9);
    cell
}

pub fn bumped(cell: &Cell<u32>) -> u32 {
    set_aside!();
    cell.replace(cell.get() + 1)
}

pub fn exchanged(left: &Cell<String>, right: &Cell<String>) {
    set_aside!();
    left.swap(right);
}

/// The same cell twice is one cell.
pub fn aliased(left: &Cell<u32>, right: &Cell<u32>) -> bool {
    set_aside!();
    left.set(40);
    right.set(right.get() + 2);
    std::ptr::eq(left, right)
}

pub fn logged(log: &RefCell<String>, line: &str) -> Result<usize, String> {
    set_aside!();
    let Ok(mut held) = log.try_borrow_mut() else {
        return Err(format!(
            "{:?} is borrowed: {}",
            log,
            log.try_borrow().is_ok()
        ));
    };
    held.push_str(line);
    Ok(held.len())
}

pub fn insisted(log: &RefCell<String>) {
    set_aside!();
    log.borrow_mut().clear();
}

pub fn abandoned(log: &RefCell<String>) {
    set_aside!();
    log.borrow_mut().push_str(" then panicked");
    panic!("left {}", log.borrow());
}

pub fn counted(counters: &Counters) -> bool {
    set_aside!();
    counters.hits.set(counters.hits.get() + 1);
    counters
        .names
        .borrow_mut()
        .push(format!("hit {}", counters.hits.get()));
    counters.hits.get() >= counters.limit
}

pub fn moved(gauges: &[Gauge]) -> i64 {
    set_aside!();
    let mut total = 0;
    for gauge in gauges {
        match gauge {
            Gauge::Fixed(value) => total += i64::from(*value),
            Gauge::Moving(value) => {
                value.set(value.get() - 1);
                total += value.get();
            }
            Gauge::Named { log } => log.borrow_mut().push('!'),
        }
    }
    total
}

pub fn relayed<Seen: Watch>(watch: &Seen, cell: &Cell<u32>, log: &RefCell<String>) -> u32 {
    set_aside!();
    cell.set(cell.get() * 10);
    log.borrow_mut().push_str("island");
    let seen = watch.seen(cell, log);
    log.borrow_mut().push_str(" again");
    seen + cell.get()
}

pub fn shared_count(count: Rc<Cell<u32>>) -> u32 {
    set_aside!();
    count.set(count.get() + 5);
    count.get()
}

pub fn kept_count(count: &Rc<Cell<u32>>) -> Rc<Cell<u32>> {
    set_aside!();
    count.set(count.get() + 1);
    Rc::clone(count)
}

pub fn shared_log(log: &Arc<RefCell<Vec<Loud>>>, number: u32) -> Option<Loud> {
    set_aside!();
    let mut held = log.borrow_mut();
    held.push(Loud(number));
    (held.len() > 2).then(|| held.remove(0))
}

pub fn nested(lists: Rc<Vec<Rc<String>>>) -> Rc<Vec<Rc<String>>> {
    set_aside!();
    for list in lists.iter() {
        println!("{list}: {}", Rc::strong_count(list));
    }
    lists
}

pub fn first_loud(louds: Rc<[Loud]>) -> u32 {
    set_aside!();
    louds.first().map_or(0, |loud| loud.0)
}

pub fn taken_apart(shared: Rc<Vec<Loud>>) -> Result<Vec<Loud>, usize> {
    set_aside!();
    Rc::try_unwrap(shared).map_err(|shared| Rc::strong_count(&shared))
}

pub fn planted(root: &Rc<Node>, name: &str) -> Rc<Node> {
    set_aside!();
    let child = Rc::new(Node {
        name: name.to_owned(),
        children: RefCell::default(),
        parent: RefCell::new(Rc::downgrade(root)),
    });
    root.children.borrow_mut().push(Rc::clone(&child));
    child
}

pub fn path(node: &Node) -> String {
    set_aside!();
    match node.parent.borrow().upgrade() {
        Some(parent) => format!("{}/{}", path(&parent), node.name),
        None => node.name.clone(),
    }
}

pub fn watched(weak: &Weak<u32>) -> Option<u32> {
    set_aside!();
    weak.upgrade()
        .map(|held| *held + Rc::weak_count(&held) as u32)
}

pub fn dangling() -> (Weak<u32>, sync::Weak<str>, Weak<[u8]>) {
    set_aside!();
    let text: Arc<str> = Arc::from("gone");
    (Weak::new(), Arc::downgrade(&text), Weak::<[u8; 0]>::new())
}

pub fn made_weak(strong: &Rc<u32>) -> Weak<u32> {
    set_aside!();
    Rc::downgrade(strong)
}

pub fn mapped(cells: &BTreeMap<String, Cell<u8>>, slots: &HashMap<u8, RefCell<String>>) {
    set_aside!();
    for (index, cell) in cells.values().enumerate() {
        cell.set(cell.get() + index as u8);
    }
    for (key, slot) in slots {
        slot.borrow_mut().push_str(&key.to_string());
    }
}

pub fn remembered<'text>(last: &Cell<&'text str>, next: &'text str) -> &'text str {
    set_aside!();
    last.replace(next)
}

pub fn leaked(log: &RefCell<String>) {
    set_aside!();
    std::mem::forget(log.borrow());
}

fn by_value() {
    println!("{:?}", doubled(Cell::new(21)));
    println!("{:?}", pushed(RefCell::new(vec![1])));
    let borrowed = RefCell::new(vec![2]);
    std::mem::forget(borrowed.borrow());
    let moved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pushed(borrowed)));
    println!("moved while borrowed: {}", moved.is_err());
}

fn lent() {
    let cell = Cell::new(1);
    println!("{} {}", bumped(&cell), bumped(&cell));
    cell.set(cell.get() + 10);
    println!("{} then {}", bumped(&cell), cell.get());
    println!("{} {}", aliased(&cell, &cell), cell.get());
    let (left, right) = (Cell::new("left".to_owned()), Cell::new("right".to_owned()));
    exchanged(&left, &right);
    println!("{} {}", left.take(), right.take());
    let numbers = [Cell::new(1), Cell::new(2)];
    for number in &numbers {
        bumped(number);
    }
    println!("{numbers:?}");
    let text = Cell::new("first");
    println!("{} {}", remembered(&text, "second"), text.get());
}

fn borrowed() {
    let log = RefCell::new("log:".to_owned());
    println!("{:?} {:?}", logged(&log, " one"), log);
    {
        let reading = log.borrow();
        println!("{:?} {}", logged(&log, " two"), reading);
        let again = log.borrow();
        println!("{} {}", reading.len(), again.len());
    }
    {
        let mut writing = log.borrow_mut();
        println!("{:?}", logged(&log, " three"));
        writing.push_str(" mine");
    }
    println!("{:?} {:?}", logged(&log, " four"), log);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| abandoned(&log)));
    println!("{} {:?}", caught.is_err(), log.try_borrow_mut().is_ok());
    leaked(&log);
    println!(
        "{} {}",
        log.try_borrow_mut().is_ok(),
        log.try_borrow().is_ok()
    );
}

fn within() {
    let counters = Counters {
        hits: Cell::new(0),
        names: RefCell::default(),
        limit: 2,
    };
    println!("{} {}", counted(&counters), counted(&counters));
    counters.names.borrow_mut().clear();
    println!("{} {counters:?}", counted(&counters));
    let gauges = [
        Gauge::Fixed(3),
        Gauge::Moving(Cell::new(10)),
        Gauge::Named {
            log: RefCell::new("named".to_owned()),
        },
    ];
    println!("{} {gauges:?}", moved(&gauges));
    let cells = BTreeMap::from([
        ("low".to_owned(), Cell::new(1)),
        ("top".to_owned(), Cell::new(1)),
    ]);
    let slots = HashMap::from([(7, RefCell::new("slot ".to_owned()))]);
    mapped(&cells, &slots);
    println!("{cells:?} {slots:?}");
}

fn called_back() {
    let (cell, log) = (Cell::new(2), RefCell::new(String::new()));
    println!("{}", relayed(&Watcher(3), &cell, &log));
    println!("{} {}", cell.get(), log.borrow());
}

#[expect(
    clippy::arc_with_non_send_sync,
    reason = "an `Arc` of a cell crosses as an `Rc` of one does"
)]
fn shared() {
    let count = Rc::new(Cell::new(1));
    println!("{} {}", shared_count(Rc::clone(&count)), count.get());
    count.set(100);
    let kept = kept_count(&count);
    println!(
        "{} {} {}",
        kept.get(),
        Rc::ptr_eq(&kept, &count),
        Rc::strong_count(&count)
    );
    kept.set(7);
    println!("{}", shared_count(count));
    println!("{:?}", Rc::try_unwrap(kept));
    let log = Arc::new(RefCell::new(vec![Loud(1)]));
    println!("{:?}", shared_log(&log, 2));
    println!("{:?}", shared_log(&log, 3));
    log.borrow_mut().push(Loud(4));
    println!("{log:?}");
    let reading = log.borrow();
    let other = Arc::clone(&log);
    println!("{} {}", reading.len(), Arc::strong_count(&other));
    drop(reading);
    drop(other);
    println!("last");
    drop(log);
    let inner = Rc::new("inner".to_owned());
    let lists = nested(Rc::new(vec![Rc::clone(&inner), inner]));
    println!(
        "{} {}",
        lists.len(),
        lists.first().map_or(0, Rc::strong_count)
    );
}

fn destroyed() {
    let louds: Rc<[Loud]> = Rc::from(vec![Loud(10), Loud(11)]);
    println!("{}", first_loud(Rc::clone(&louds)));
    println!("ours");
    drop(louds);
    println!("{}", first_loud(Rc::from(vec![Loud(12)])));
    println!("{:?}", taken_apart(Rc::new(vec![Loud(13)])));
    let shared = Rc::new(vec![Loud(14)]);
    println!("{:?}", taken_apart(Rc::clone(&shared)));
    let mut only = shared;
    Rc::get_mut(&mut only)
        .into_iter()
        .for_each(|held| held.push(Loud(15)));
    println!("{only:?}");
}

fn trees() {
    let root = Rc::new(Node {
        name: "root".to_owned(),
        children: RefCell::default(),
        parent: RefCell::new(Weak::new()),
    });
    let child = planted(&root, "child");
    let leaf = planted(&child, "leaf");
    println!("{} {}", path(&leaf), root.children.borrow().len());
    println!("{} {}", Rc::strong_count(&child), Rc::weak_count(&child));
    println!(
        "{:?}",
        child.parent.borrow().upgrade().map(|up| up.name.clone())
    );
    drop(root);
    println!("{}", path(&leaf));
}

fn weakly() {
    let strong = Rc::new(40);
    let weak = made_weak(&strong);
    println!("{:?} {}", watched(&weak), Rc::weak_count(&strong));
    let given = Rc::downgrade(&strong);
    println!("{:?} {:?}", watched(&given), given.upgrade());
    drop(strong);
    println!("{:?} {:?}", watched(&weak), weak.upgrade());
    let (empty, text, bytes) = dangling();
    println!(
        "{:?} {:?} {:?}",
        empty.upgrade(),
        text.upgrade(),
        bytes.upgrade()
    );
}

pub fn main() {
    by_value();
    lent();
    borrowed();
    within();
    called_back();
    shared();
    destroyed();
    trees();
    weakly();
}

pub fn panic_case_borrowed_by_the_program() {
    let log = RefCell::new("held".to_owned());
    let _reading = log.borrow();
    insisted(&log);
}

pub fn panic_case_borrowed_by_the_island() {
    let log = RefCell::new("held".to_owned());
    leaked(&log);
    log.borrow_mut().clear();
}
