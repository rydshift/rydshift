//! Covers: fixtures_islands::island_kept_references.
//! Values that stay in the island inside what the program shares with it or lends it: allocations
//! of one, of what holds some and of a cell of one, weak references to them, values that change
//! through a shared reference in a slice lent for a call, errors with payloads of the island's, and
//! a reference given back to a generic struct that holds one. An allocation of one that borrows
//! the text it was lent outlives the call, and the text with it, an atomic one let go of on
//! another thread among them.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::io::{self, ErrorKind};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::thread;

/// A number on the heap behind a raw pointer, which only the island holds.
pub struct Engine {
    speed: *mut u32,
    name: String,
}

// SAFETY: the pointer is the one way to the number, which nothing changes through `&Engine`.
unsafe impl Send for Engine {}
// SAFETY: as above.
unsafe impl Sync for Engine {}

impl Engine {
    pub fn new(name: &str, speed: u32) -> Engine {
        Engine {
            speed: Box::into_raw(Box::new(speed)),
            name: name.to_owned(),
        }
    }

    pub fn speed(&self) -> u32 {
        // SAFETY: `new` made the box, which only `drop` frees.
        unsafe { *self.speed }
    }

    pub fn tune(&mut self, by: u32) {
        // SAFETY: as in `speed`.
        unsafe { *self.speed += by };
    }
}

impl Clone for Engine {
    fn clone(&self) -> Engine {
        Engine::new(&format!("{}'", self.name), self.speed())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        println!("drop {} at {}", self.name, self.speed());
        // SAFETY: as in `speed`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.speed) });
    }
}

impl fmt::Debug for Engine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}@{}", self.name, self.speed())
    }
}

/// A count that changes through a shared reference.
pub struct Dial {
    turns: Cell<u32>,
    mark: *const u8,
}

impl Dial {
    pub fn new(turns: u32) -> Dial {
        Dial {
            turns: Cell::new(turns),
            mark: b"dial".as_ptr(),
        }
    }

    pub fn turn(&self) -> u32 {
        // SAFETY: the text lives for the whole run.
        let step = u32::from(unsafe { *self.mark } == b'd');
        self.turns.set(self.turns.get() + step);
        self.turns.get()
    }
}

impl Drop for Dial {
    fn drop(&mut self) {
        println!("drop a dial of {}", self.turn());
    }
}

/// A total any thread may add to.
pub struct Ledger {
    total: Mutex<u64>,
    unit: *const u64,
}

// SAFETY: the pointer is to a static, which nothing changes.
unsafe impl Send for Ledger {}
// SAFETY: as above.
unsafe impl Sync for Ledger {}

static UNIT: u64 = 10;

impl Ledger {
    pub fn new() -> Ledger {
        Ledger {
            total: Mutex::new(0),
            unit: &UNIT,
        }
    }

    pub fn add(&self, count: u64) -> u64 {
        let mut total = self.total.lock().unwrap_or_else(|held| held.into_inner());
        // SAFETY: the static lives for the whole run.
        *total += count * unsafe { *self.unit };
        *total
    }
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

/// What holds a value of any type beside a number.
#[derive(Debug)]
pub struct Numbered<T> {
    pub number: u32,
    pub value: T,
}

/// A failure only the island has.
#[derive(Debug)]
struct Stalled(*const u8);

// SAFETY: the pointer is never read through.
unsafe impl Send for Stalled {}
// SAFETY: as above.
unsafe impl Sync for Stalled {}

impl fmt::Display for Stalled {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(if self.0.is_null() {
            "stalled"
        } else {
            "running"
        })
    }
}

impl std::error::Error for Stalled {}

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

pub fn shared_speed(engine: &Rc<Engine>) -> (u32, usize, usize) {
    set_aside!();
    (
        engine.speed(),
        Rc::strong_count(engine),
        Rc::weak_count(engine),
    )
}

pub fn kept_on(engine: Rc<Engine>, others: &mut Vec<Rc<Engine>>) -> usize {
    set_aside!();
    others.push(Rc::clone(&engine));
    Rc::strong_count(&engine)
}

pub fn retuned(mut engine: Rc<Engine>) -> Rc<Engine> {
    set_aside!();
    Rc::make_mut(&mut engine).tune(100);
    engine
}

pub fn watched(engine: &Weak<Engine>) -> String {
    set_aside!();
    engine
        .upgrade()
        .map_or_else(|| "gone".to_owned(), |engine| format!("{engine:?}"))
}

pub fn fleet_speed(fleet: &Rc<Vec<(Engine, u8)>>) -> u32 {
    set_aside!();
    fleet
        .iter()
        .map(|(engine, weight)| engine.speed() * u32::from(*weight))
        .sum()
}

pub fn turned(dials: &[Dial]) -> Vec<u32> {
    set_aside!();
    dials.iter().map(Dial::turn).collect()
}

#[expect(
    clippy::ptr_arg,
    reason = "a vector lent is written as one, unlike a slice"
)]
pub fn turned_back(dials: &Vec<Dial>, between: impl Fn(usize) -> u32) -> Vec<(u32, u32)> {
    set_aside!();
    dials
        .iter()
        .enumerate()
        .map(|(index, dial)| (dial.turn(), between(index)))
        .collect()
}

pub fn turned_in_common(dials: &Rc<[Dial]>) -> (u32, Rc<[Dial]>) {
    set_aside!();
    (dials.iter().map(Dial::turn).sum(), Rc::clone(dials))
}

pub fn swapped(slot: &Rc<RefCell<Engine>>, next: Engine) -> Engine {
    set_aside!();
    slot.replace(next)
}

pub fn tuned_all(engines: &RefCell<Vec<Engine>>) -> usize {
    set_aside!();
    let mut engines = engines.borrow_mut();
    engines.iter_mut().for_each(|engine| engine.tune(1));
    let first = engines.first().cloned();
    engines.extend(first);
    engines.len()
}

pub fn totalled(ledger: Arc<Ledger>, count: u64) -> u64 {
    set_aside!();
    ledger.add(count)
}

pub fn stalled(code: u8) -> Arc<io::Error> {
    let byte = &code as *const u8;
    // SAFETY: the byte is the parameter's, which is live.
    let pointer = if unsafe { *byte } == 0 {
        std::ptr::null()
    } else {
        byte
    };
    Arc::new(io::Error::new(ErrorKind::TimedOut, Stalled(pointer)))
}

pub fn is_stalled(error: &Arc<io::Error>) -> (bool, usize) {
    let stalled = error
        .get_ref()
        .is_some_and(|payload| payload.is::<Stalled>());
    (stalled, Arc::strong_count(error))
}

/// Whether the error lent is the one only the island has.
pub fn was_stalled(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|payload| payload.is::<Stalled>())
}

/// A row of numbered engines only the island has.
pub struct Garage {
    parked: Vec<Numbered<Engine>>,
    sign: *const u8,
}

impl Garage {
    pub fn new(count: u32) -> Garage {
        let numbered = |number| Numbered {
            number,
            value: Engine::new(&format!("g{number}"), number * 10),
        };
        Garage {
            parked: (0..count).map(numbered).collect(),
            sign: b"garage".as_ptr(),
        }
    }

    pub fn all(&self) -> &Vec<Numbered<Engine>> {
        &self.parked
    }

    pub fn at(&self, index: usize) -> Option<&Numbered<Engine>> {
        // SAFETY: the text lives for the whole run.
        self.parked
            .get(index + usize::from(unsafe { *self.sign } != b'g'))
    }
}

/// The faster of the two, where the program holds it.
pub fn faster<'held>(
    left: &'held Numbered<Engine>,
    right: &'held Numbered<Engine>,
) -> &'held Numbered<Engine> {
    set_aside!();
    if left.value.speed() >= right.value.speed() {
        left
    } else {
        right
    }
}

/// The engine itself, out of what holds it.
pub fn engine_of(numbered: &Numbered<Engine>) -> &Engine {
    set_aside!();
    &numbered.value
}

/// The dial of the two that turned further, which turns where the program holds it.
pub fn further(dials: &(Dial, Dial)) -> &Dial {
    set_aside!();
    if dials.0.turn() >= dials.1.turn() {
        &dials.0
    } else {
        &dials.1
    }
}

fn shares() {
    let engine = Rc::new(Engine::new("v8", 8));
    let weak = Rc::downgrade(&engine);
    println!("{:?} {}", shared_speed(&engine), engine.speed());
    let mut others = Vec::new();
    println!("{}", kept_on(Rc::clone(&engine), &mut others));
    println!("{} {:?}", Rc::strong_count(&engine), others);
    println!("{}", others.iter().all(|other| Rc::ptr_eq(other, &engine)));
    println!("{}", watched(&weak));
    drop(others);
    let tuned = retuned(engine);
    println!("{tuned:?} {} {}", watched(&weak), weak.upgrade().is_none());
    let mut tuned = tuned;
    if let Some(engine) = Rc::get_mut(&mut tuned) {
        engine.tune(1);
    }
    println!("{:?}", shared_speed(&tuned));
    match Rc::try_unwrap(tuned) {
        Ok(engine) => println!("alone: {engine:?}"),
        Err(engine) => println!("shared: {engine:?}"),
    }
}

fn holds() {
    let fleet = Rc::new(vec![(Engine::new("a", 1), 2), (Engine::new("b", 3), 4)]);
    println!("{}", fleet_speed(&fleet));
    println!(
        "{:?} {}",
        fleet,
        fleet.iter().map(|(engine, _)| engine.speed()).sum::<u32>()
    );
    let again = Rc::clone(&fleet);
    drop(fleet);
    println!("{}", fleet_speed(&again));
    drop(again);
    let slot = Rc::new(RefCell::new(Engine::new("old", 1)));
    let out = swapped(&slot, Engine::new("new", 2));
    println!("{out:?} {:?}", slot.borrow());
    slot.borrow_mut().tune(5);
    let last = swapped(&slot, out);
    println!("{last:?} {}", slot.borrow().speed());
    let engines = RefCell::new(vec![Engine::new("x", 1), Engine::new("y", 2)]);
    println!("{}", tuned_all(&engines));
    println!("{:?}", engines.borrow());
}

fn changes() {
    let dials = vec![Dial::new(0), Dial::new(10)];
    println!("{:?}", turned(&dials));
    println!("{:?}", dials.iter().map(Dial::turn).collect::<Vec<_>>());
    println!(
        "{:?}",
        turned_back(&dials, |index| dials.get(index).map_or(0, Dial::turn))
    );
    println!("{}", dials.first().map_or(0, Dial::turn));
    drop(dials);
    let common: Rc<[Dial]> = Rc::from(vec![Dial::new(100), Dial::new(200)]);
    let (sum, same) = turned_in_common(&common);
    println!("{sum} {}", same.first().map_or(0, Dial::turn));
    println!(
        "{} {}",
        common.first().map_or(0, Dial::turn),
        Rc::ptr_eq(&common, &same)
    );
}

fn crosses_threads() {
    let ledger = Arc::new(Ledger::new());
    let adding: Vec<_> = (1..=4)
        .map(|count| {
            let ledger = Arc::clone(&ledger);
            thread::spawn(move || {
                ledger.add(count);
                totalled(ledger, count);
            })
        })
        .collect();
    let finished = adding
        .into_iter()
        .filter(|_| true)
        .map(thread::JoinHandle::join);
    println!("{}", finished.filter(Result::is_ok).count());
    println!("{} {}", ledger.add(0), Arc::strong_count(&ledger));
}

fn errors() {
    for code in [0, 1] {
        let error = stalled(code);
        println!("{error} {:?} {:?}", error.kind(), is_stalled(&error));
        let other = Arc::clone(&error);
        println!("{:?} {}", is_stalled(&other), was_stalled(&error));
        drop(error);
        println!(
            "{}",
            Arc::try_unwrap(other).is_ok_and(|error| was_stalled(&error))
        );
    }
}

fn shown() {
    let garage = Garage::new(3);
    let all = garage.all();
    println!(
        "{} {}",
        all.len(),
        all.iter().map(|one| one.value.speed()).sum::<u32>()
    );
    if let Some(one) = garage.at(2) {
        println!("{one:?} {}", one.number);
    }
    println!("{}", garage.at(3).is_none());
    let copied: Vec<Engine> = all.iter().map(|one| one.value.clone()).collect();
    println!("{copied:?}");
}

fn answers() {
    let (slow, quick) = (
        Numbered {
            number: 1,
            value: Engine::new("slow", 5),
        },
        Numbered {
            number: 2,
            value: Engine::new("quick", 50),
        },
    );
    let best = faster(&slow, &quick);
    println!("{best:?} {}", best.value.speed());
    println!("{:?}", engine_of(best));
    let mut quick = quick;
    quick.value.tune(1);
    println!("{:?} {:?}", engine_of(&quick), engine_of(&slow));
    let dials = (Dial::new(5), Dial::new(3));
    let turned = further(&dials);
    println!("{} {}", turned.turn(), dials.0.turn());
}

/// A place in text it borrows, behind a raw pointer, whose values stay in the island.
pub struct Cursor<'text> {
    text: &'text str,
    at: *const u8,
}

impl Cursor<'_> {
    /// The text from the place on.
    pub fn rest(&self) -> String {
        let skipped = self.at.addr() - self.text.as_ptr().addr();
        self.text[skipped..].to_owned()
    }
}

// SAFETY: the pointer is into the text the cursor borrows, which any thread may read.
unsafe impl Send for Cursor<'_> {}
// SAFETY: as above.
unsafe impl Sync for Cursor<'_> {}

/// An atomic allocation of a cursor at the third byte of `text`, which it borrows.
pub fn sent_cursor(text: &str) -> Arc<Cursor<'_>> {
    Arc::new(Cursor {
        text,
        at: text.as_ptr().wrapping_add(2),
    })
}

/// An allocation of a cursor at the third byte of `text`, which it borrows.
pub fn shared_cursor(text: &str) -> Rc<Cursor<'_>> {
    Rc::new(Cursor {
        text,
        at: text.as_ptr().wrapping_add(2),
    })
}

fn borrows() {
    let text = String::from("borrowed text");
    let cursor = shared_cursor(&text);
    let other = Rc::clone(&cursor);
    println!("{} {}", cursor.rest(), Rc::strong_count(&other));
    drop(cursor);
    println!("{} {}", other.rest(), Rc::strong_count(&other));
    drop(other);
    println!("{text}");
}

/// An atomic allocation of a cursor, whose last holder lets go of it on another thread.
fn sends() {
    let text = String::from("sent text");
    let cursor = sent_cursor(&text);
    let other = Arc::clone(&cursor);
    println!("{} {}", other.rest(), Arc::strong_count(&other));
    drop(other);
    thread::scope(|scope| {
        scope.spawn(move || {
            println!("{} {}", cursor.rest(), Arc::strong_count(&cursor));
            drop(cursor);
        });
    });
    println!("{text}");
}

pub fn main() {
    borrows();
    sends();
    shares();
    holds();
    changes();
    crosses_threads();
    errors();
    shown();
    answers();
}
