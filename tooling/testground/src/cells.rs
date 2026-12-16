//! Covers: fixtures::refcell_guards, fixtures::std_cells, fixtures::static_mut_state,
//! fixtures::thread_locals, fixtures::unsafe_cells.
//! Interior and shared state: `RefCell` guards releasing their borrow where they drop (a local at
//! the end of its scope, a temporary at the end of its statement or condition, through `drop`);
//! the methods of `Cell` and `RefCell`, `RefMut::map` and their comparisons; cells made over
//! what a `&mut` reaches; `Rc` and `Arc` through `get_mut`, `make_mut` and `into_inner`; a box
//! moved out of; `Mutex` and `RwLock` of
//! values and of slices, as places replaced and inside options and results; `static mut` places
//! written from two modules; `thread_local!` keys, made by their initializers when first read,
//! through each of their methods; and `UnsafeCell` through its safe methods, its `Debug`, its
//! drop and a trait object in one.

use std::cell::{Cell, RefCell, RefMut, UnsafeCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

use crate::kit::Loud;

#[derive(Clone, Debug, Default)]
struct Config {
    name: String,
    level: u32,
}

fn bump(counter: &RefCell<Config>) -> u32 {
    let mut guard = counter.borrow_mut();
    guard.level += 1;
    guard.level
}

fn grow(values: &RefCell<Vec<i32>>, limit: usize) {
    while values.borrow().len() < limit {
        let next = i32::try_from(values.borrow().len()).unwrap_or(-1);
        values.borrow_mut().push(next * 2);
    }
}

fn pick(values: &RefCell<Vec<i32>>, which: u8) -> i32 {
    match which {
        0 => i32::try_from(values.borrow().len()).unwrap_or(-1),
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

fn guards() {
    let counter = RefCell::new(Config {
        name: "hits".to_owned(),
        level: 0,
    });
    println!(
        "{} {} {} {}",
        bump(&counter),
        bump(&counter),
        counter.borrow().name,
        counter.borrow().level
    );
    let values = RefCell::new(Vec::new());
    grow(&values, 4);
    let found = first_even(&values);
    println!("{:?} {found:?}", values.borrow());
    {
        let mut guard = values.borrow_mut();
        guard.clear();
        guard.push(7);
        drop(guard);
        values.borrow_mut().push(9);
    }
    println!("{:?} {:?}", first_even(&values), values.borrow());
    println!(
        "{} {} {} {} {:?}",
        pick(&values, 0),
        pick(&values, 1),
        pick(&values, 2),
        pick(&values, 0),
        values.borrow()
    );
    let number = RefCell::new(5);
    *number.borrow_mut() += 1;
    {
        let mut scalar = number.borrow_mut();
        *scalar *= 2;
    }
    println!("{}", number.borrow());
    let replaced = number.replace(40);
    println!(
        "{replaced} {} {}",
        number.replace_with(|value| *value + 4),
        number.into_inner()
    );
    let refcell = RefCell::new(vec![1, 2, 3]);
    let previous = refcell.replace_with(|values| values.iter().map(|value| value * 2).collect());
    println!("{previous:?} {:?}", refcell.borrow());
    let taken = refcell.take();
    println!("{taken:?} {:?}", refcell.into_inner());
    let config = RefCell::new(Config {
        name: "cell".to_owned(),
        level: 3,
    });
    {
        let mut level = RefMut::map(config.borrow_mut(), |config| &mut config.level);
        *level += 1;
    }
    RefMut::map(config.borrow_mut(), |config| &mut config.name).push_str("-mapped");
    println!(
        "{:?} {:?} {:?}",
        config.borrow(),
        RefCell::new(3).partial_cmp(&RefCell::new(8)),
        RefCell::new(3).cmp(&RefCell::new(8))
    );
    let cell = Cell::new(7);
    let text = Cell::new(String::from("taken"));
    println!(
        "{} {} {:?} {:?} {:?} {:?}",
        cell.take(),
        cell.get(),
        text.take(),
        text.take(),
        Cell::new(2).partial_cmp(&Cell::new(5)),
        Cell::new(2).cmp(&Cell::new(5))
    );
}

fn counted() {
    let boxed = Box::new(Config {
        name: "boxed".to_owned(),
        level: 1,
    });
    let inner = *boxed;
    let mut shared = Rc::new(5);
    if let Some(value) = Rc::get_mut(&mut shared) {
        *value += 1;
    }
    let other = Rc::clone(&shared);
    let blocked = Rc::get_mut(&mut shared).is_none();
    *Rc::make_mut(&mut shared) += 10;
    println!("{inner:?} {blocked} {shared} {other}");
    drop(other);
    println!("{:?}", Rc::into_inner(shared));
    let mut config = Rc::new(Config {
        name: "rc".to_owned(),
        level: 2,
    });
    let alias = Rc::clone(&config);
    Rc::make_mut(&mut config).level = 9;
    if let Some(unique) = Rc::get_mut(&mut config) {
        unique.name.push('!');
    }
    println!("{config:?} {alias:?}");
    println!("{:?}", Rc::into_inner(alias).map(|config| config.level));
    let mut atomic = Arc::new(String::from("arc"));
    Arc::make_mut(&mut atomic).push_str("-mut");
    println!(
        "{atomic} {:?}",
        Arc::get_mut(&mut atomic).map(|text| text.len())
    );
    println!("{:?}", Arc::into_inner(atomic));
}

fn locks() {
    let mut mutex = Mutex::new(3);
    *mutex.get_mut().unwrap() += 1;
    let mut guarded = Mutex::new(Config::default());
    guarded.get_mut().unwrap().name.push_str("locked");
    println!("{} {:?}", mutex.lock().unwrap(), guarded.lock().unwrap());
    let mutex_slice: Box<Mutex<[i32]>> = Box::new(Mutex::new([1, 2, 3]));
    mutex_slice.lock().unwrap()[1] = 8;
    let rwlock_slice: Box<RwLock<[i32]>> = Box::new(RwLock::new([4, 5]));
    rwlock_slice.write().unwrap()[0] = 9;
    println!(
        "{:?} {:?}",
        &*mutex_slice.lock().unwrap(),
        &*rwlock_slice.read().unwrap()
    );
    let mut locks = [Mutex::new(1), Mutex::new(2)];
    *locks.first_mut().unwrap() = Mutex::new(3);
    *locks.get_mut(1).unwrap() = Mutex::new(4);
    locks[0] = Mutex::new(5);
    for lock in &mut locks {
        #[expect(
            clippy::mut_mutex_lock,
            reason = "a mutable lock place is locked, then replaced"
        )]
        let value = *lock.lock().unwrap();
        *lock = Mutex::new(value + 10);
    }
    println!(
        "{} {}",
        *locks[0].lock().unwrap(),
        *locks[1].lock().unwrap()
    );
    let mut optional = Some(Mutex::new(6));
    *optional.as_mut().unwrap() = Mutex::new(7);
    let mut resulted: Result<Mutex<i32>, Mutex<i32>> = Err(Mutex::new(8));
    if let Err(lock) = resulted.as_mut() {
        *lock = Mutex::new(9);
    }
    println!(
        "{} {}",
        *optional.unwrap().lock().unwrap(),
        *resulted.unwrap_err().lock().unwrap()
    );
}

static mut COUNTER: u32 = 0;
static mut LABEL: &str = "start";
static mut TOTALS: [u64; 3] = [0; 3];

mod other {
    pub static mut SHARED: i64 = -1;

    pub fn bump() -> i64 {
        // SAFETY: translated code runs on one thread, and nothing else reaches this static.
        unsafe {
            SHARED += 10;
            SHARED
        }
    }
}

fn count() -> u32 {
    // SAFETY: translated code runs on one thread, and nothing else reaches this static.
    unsafe {
        COUNTER += 1;
        COUNTER
    }
}

fn statics() {
    println!("{} {} {}", count(), count(), count());
    // SAFETY: translated code runs on one thread, and nothing else reaches these statics.
    let (label, totals) = unsafe {
        LABEL = "changed";
        TOTALS[1] = 7;
        TOTALS[2] += 5;
        (LABEL, TOTALS)
    };
    println!("{label} {totals:?} {}", other::bump());
    // SAFETY: translated code runs on one thread, and nothing else reaches this static.
    unsafe {
        other::SHARED = 100;
    }
    println!("{}", other::bump());
}

thread_local! {
    static TALLY: Cell<u32> = {
        println!("TALLY is made");
        Cell::new(1)
    };
    static PRESET: Cell<u32> = {
        println!("PRESET is made");
        Cell::new(100)
    };
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static NAMES: RefCell<Vec<u32>> = {
        println!("NAMES is made");
        RefCell::new(vec![1, 2])
    };
    static TOTAL: RefCell<u64> = const { RefCell::new(10) };
}

thread_local! {
    static GUARDED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

fn thread_locals() {
    println!("before any read");
    println!("{} {}", TALLY.get(), TALLY.get());
    TALLY.set(5);
    println!("{} {}", TALLY.get(), TALLY.replace(7));
    TALLY.update(|value| value * 3);
    println!("{} {} {}", TALLY.get(), TALLY.take(), TALLY.get());
    let tried: Result<u32, std::thread::AccessError> = TALLY.try_with(|tally| tally.get() + 1);
    let doubled = TALLY.with(|tally| {
        tally.set(tally.get() + 4);
        tally.get() * 2
    });
    PRESET.set(3);
    println!("{tried:?} {doubled} {}", PRESET.get());
    let nested = TALLY.with(|tally| {
        DEPTH.with(|depth| {
            depth.set(depth.get() + 1);
            tally.get() + depth.get()
        })
    });
    println!("{nested} {}", DEPTH.get());
    NAMES.with_borrow_mut(|names| names.push(3));
    println!(
        "{} {} {:?} {:?}",
        NAMES.with_borrow(|names| names.len()),
        NAMES.with(|names| names.borrow().len()),
        NAMES.replace(vec![9]),
        NAMES.take()
    );
    NAMES.set(vec![4, 5]);
    NAMES.with_borrow(|names| println!("{names:?}"));
    TOTAL.with_borrow_mut(|total| *total += 5);
    println!("{}", TOTAL.with_borrow(|total| *total));
    TOTAL.set(1);
    println!(
        "{} {} {}",
        TOTAL.replace(2),
        TOTAL.take(),
        TOTAL.with_borrow(|total| *total)
    );
}

trait Named {
    fn name(&self) -> String;
}

impl Named for Loud {
    fn name(&self) -> String {
        self.0.to_uppercase()
    }
}

/// Cells over places a `&mut` reaches, which every write through the cell changes: a number, a
/// struct and the elements of a slice.
fn borrowed_cells() {
    let mut count = 3u32;
    let counter = Cell::from_mut(&mut count);
    counter.set(counter.get() * 7);
    let read = counter.get();
    println!("from_mut {read} {count}");
    let mut config = Config {
        name: "placed".to_owned(),
        level: 1,
    };
    let held = Cell::from_mut(&mut config);
    held.set(Config {
        name: "set".to_owned(),
        level: 2,
    });
    let taken = held.take();
    println!("{taken:?} {config:?}");
    let mut numbers = [1u16, 2, 3];
    let elements: &Cell<[u16]> = Cell::from_mut(&mut numbers[..]);
    println!("{}", std::mem::size_of_val(elements));
    numbers[0] = 4;
    println!("{numbers:?}");
}

fn unsafe_cells() {
    let mut cell = UnsafeCell::new(41_u8);
    *cell.get_mut() += 1;
    println!(
        "{} {:?} {:#?}",
        cell.into_inner(),
        UnsafeCell::new(3_u8),
        UnsafeCell::new("x")
    );
    let mut number = 7_u16;
    let viewed = UnsafeCell::from_mut(&mut number);
    *viewed.get_mut() *= 3;
    println!("{number}");
    let made: UnsafeCell<Vec<u8>> = UnsafeCell::default();
    println!("{:?}", made.into_inner());
    let loud = UnsafeCell::new(Loud("held"));
    println!("made {}", loud.into_inner().0);
    {
        let _dropped = UnsafeCell::new(Loud("scoped"));
        println!("in scope");
    }
    let mut named: Box<UnsafeCell<dyn Named>> = Box::new(UnsafeCell::new(Loud("boxed")));
    println!("{}", named.get_mut().name());
}

pub fn main() {
    unsafe_cells();
    borrowed_cells();
    guards();
    counted();
    locks();
    statics();
    thread_locals();
}

pub fn panic_case_with_borrow_mut_while_borrowed() {
    GUARDED.with_borrow(|_held| {
        GUARDED.with_borrow_mut(|held| held.push(1));
    });
}
