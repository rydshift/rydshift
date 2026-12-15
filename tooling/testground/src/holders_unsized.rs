//! Covers: fixtures::unsized_holders.
//! What holds a value unsized with it, whatever stands between: a struct in a cell in a shared
//! pointer, a buffered stream, a guard, a cell given by value; made a trait object, an iterator, a
//! future, a function or a slice, and made the object of a supertrait where it holds one.

use std::cell::{Cell, RefCell, RefMut};
use std::fmt::Debug;
use std::future::Future;
use std::io::{BufRead, BufReader, BufWriter, Cursor, LineWriter, Read, Write};
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::{Mutex, PoisonError, RwLock};
use std::task::{Context, Poll, Waker};

struct Wrap<T: ?Sized> {
    turns: u32,
    value: T,
}

trait Named {
    fn name(&self) -> String;
}

trait Counter: Named + Debug {
    fn count(&mut self) -> u32;
}

#[derive(Debug)]
struct Tally {
    made: u32,
}

impl Named for Tally {
    fn name(&self) -> String {
        format!("tally {}", self.made)
    }
}

impl Counter for Tally {
    fn count(&mut self) -> u32 {
        self.made += 1;
        self.made
    }
}

impl Drop for Tally {
    fn drop(&mut self) {
        println!("drop tally {}", self.made);
    }
}

/// An iterator of the program's that says when it is dropped.
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown {}", self.0);
    }
}

/// A future that is ready at its second poll.
struct Twice(bool);

impl Future for Twice {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 {
            return Poll::Ready("ready");
        }
        self.0 = true;
        Poll::Pending
    }
}

/// A writer that says what reaches it.
#[derive(Debug)]
struct Told(Vec<u8>);

impl Write for Told {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        println!("write {:?}", String::from_utf8_lossy(bytes));
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        println!("flush");
        Ok(())
    }
}

fn nested() {
    let tally = Rc::new(RefCell::new(Wrap {
        turns: 0,
        value: Tally { made: 3 },
    }));
    let object: Rc<RefCell<Wrap<dyn Counter>>> = tally.clone();
    {
        let mut held = object.borrow_mut();
        held.turns += 5;
        println!("{} {}", held.value.count(), held.value.name());
    }
    tally.borrow_mut().turns += 1;
    println!(
        "{} {} {}",
        object.borrow().turns,
        tally.borrow().value.made,
        Rc::strong_count(&tally)
    );
    let named: Rc<RefCell<Wrap<dyn Named>>> = object.clone();
    object.borrow_mut().turns += 1;
    println!("{} {}", named.borrow().turns, named.borrow().value.name());
    named.borrow_mut().turns = 40;
    println!("{}", tally.borrow().turns);
    drop(tally);
    drop(object);
    println!("last");
    drop(named);
}

fn supertraits() {
    let counter: Rc<RefCell<dyn Counter>> = Rc::new(RefCell::new(Tally { made: 10 }));
    let named: Rc<RefCell<dyn Named>> = counter.clone();
    let weak: Weak<RefCell<dyn Named>> = Rc::downgrade(&named);
    println!("{} {}", counter.borrow_mut().count(), named.borrow().name());
    {
        let guard: RefMut<'_, dyn Named> = {
            let guard: RefMut<'_, dyn Counter> = counter.borrow_mut();
            guard
        };
        println!("{} {}", guard.name(), named.try_borrow().is_err());
    }
    drop(counter);
    println!("{}", weak.upgrade().is_some());
    drop(named);
    println!("{}", weak.upgrade().is_some());

    let boxed: Box<Wrap<dyn Counter>> = Box::new(Wrap {
        turns: 2,
        value: Tally { made: 20 },
    });
    let debug: Box<Wrap<dyn Debug>> = boxed;
    println!("{} {:?}", debug.turns, &debug.value);
    drop(debug);
    let locked: Box<Mutex<dyn Counter>> = Box::new(Mutex::new(Tally { made: 30 }));
    let named: Box<Mutex<dyn Named>> = locked;
    println!(
        "{}",
        named.lock().unwrap_or_else(PoisonError::into_inner).name()
    );
    let mut wrapped = Wrap {
        turns: 1,
        value: Tally { made: 50 },
    };
    let counter: &mut Wrap<dyn Counter> = &mut wrapped;
    counter.value.count();
    let named: &mut Wrap<dyn Named> = counter;
    named.turns = 9;
    println!("{}", named.value.name());
    println!("{} {}", wrapped.turns, wrapped.value.made);
}

fn streams() -> std::io::Result<()> {
    let mut reader: Box<BufReader<dyn Read>> =
        Box::new(BufReader::new(Cursor::new(b"one\ntwo\nthree".to_vec())));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    println!("{line:?} {:?}", String::from_utf8_lossy(reader.buffer()));
    let mut rest = String::new();
    reader.read_to_string(&mut rest)?;
    println!("{rest:?}");

    let mut writer = BufWriter::with_capacity(8, Told(Vec::new()));
    writer.write_all(b"ab")?;
    {
        let object: &mut BufWriter<dyn Write> = &mut writer;
        object.write_all(b"cd")?;
        println!("{:?}", object.buffer());
        object.write_all(b"efghijkl")?;
        object.write_all(b"mn")?;
    }
    println!("{:?} {:?}", writer.buffer(), writer.get_ref());
    let lines: &mut LineWriter<dyn Write> = &mut LineWriter::new(Told(Vec::new()));
    lines.write_all(b"held")?;
    lines.write_all(b" line\nnext")?;
    let owned: Box<BufWriter<dyn Write>> = Box::new(writer);
    println!("dropping");
    drop(owned);
    Ok(())
}

fn iterators() {
    let counting = Rc::new(RefCell::new(Countdown(4)));
    let object: Rc<RefCell<dyn Iterator<Item = u32>>> = counting.clone();
    println!("{:?}", object.borrow_mut().next());
    println!("{:?}", counting.borrow_mut().next());
    println!("{:?}", object.borrow().size_hint());
    drop(counting);
    println!("shared");
    drop(object);
    let mut boxed: Box<Wrap<dyn Iterator<Item = u32>>> = Box::new(Wrap {
        turns: 0,
        value: Countdown(3),
    });
    println!("{:?} {:?}", boxed.value.next(), boxed.value.nth(1));
    drop(boxed);
    let once: Rc<RefCell<Wrap<dyn Iterator<Item = u32>>>> = Rc::new(RefCell::new(Wrap {
        turns: 0,
        value: 7..9,
    }));
    once.borrow_mut().turns += 1;
    println!(
        "{:?} {}",
        once.borrow_mut().value.next(),
        once.borrow().turns
    );
    println!("{:?}", once.borrow_mut().value.next());
}

fn futures() {
    let mut context = Context::from_waker(Waker::noop());
    let mut future: Pin<Box<Wrap<dyn Future<Output = &'static str>>>> = Box::pin(Wrap {
        turns: 3,
        value: Twice(false),
    });
    println!("{}", future.turns);
    for _ in 0..2 {
        let polled = pinned_value(&mut future).poll(&mut context);
        println!("{polled:?}");
    }
}

/// The pin of the future the struct a pinned box holds has.
fn pinned_value<'held>(
    future: &'held mut Pin<Box<Wrap<dyn Future<Output = &'static str>>>>,
) -> Pin<&'held mut (dyn Future<Output = &'static str> + 'static)> {
    // SAFETY: the value is not moved out of what is pinned, and nothing else reaches it.
    unsafe { future.as_mut().map_unchecked_mut(|held| &mut held.value) }
}

#[expect(
    clippy::type_complexity,
    reason = "the types written out are what the fixture unsizes"
)]
fn functions() {
    let base = String::from("base");
    let adding: Rc<RefCell<Wrap<dyn FnMut(u32) -> String>>> = Rc::new(RefCell::new(Wrap {
        turns: 0,
        value: {
            let mut total = 0u32;
            move |by| {
                total += by;
                format!("{base} {total}")
            }
        },
    }));
    println!("{}", (adding.borrow_mut().value)(2));
    adding.borrow_mut().turns += 1;
    println!(
        "{} {}",
        (adding.borrow_mut().value)(3),
        adding.borrow().turns
    );
    let shared: Box<Wrap<dyn Fn(u32) -> u32>> = Box::new(Wrap {
        turns: 1,
        value: |value| value * 2,
    });
    println!("{}", (shared.value)(shared.turns + 20));
}

fn slices() {
    let held = Rc::new(RefCell::new(Wrap {
        turns: 0,
        value: [1u32, 2, 3],
    }));
    let slice: Rc<RefCell<Wrap<[u32]>>> = held.clone();
    {
        let mut borrowed = slice.borrow_mut();
        borrowed.turns = 2;
        if let Some(first) = borrowed.value.first_mut() {
            *first = 10;
        }
        borrowed.value.reverse();
    }
    println!("{} {:?}", held.borrow().turns, held.borrow().value);
    let mut wrapped = Wrap {
        turns: 1,
        value: ["a", "b"],
    };
    let lent: &mut Wrap<[&str]> = &mut wrapped;
    lent.value.swap(0, 1);
    lent.turns += 1;
    println!("{} {}", lent.value.len(), lent.value.join("-"));
    println!("{} {:?}", wrapped.turns, wrapped.value);
    let boxed: Box<Wrap<[Tally]>> = Box::new(Wrap {
        turns: 0,
        value: [Tally { made: 1 }, Tally { made: 2 }],
    });
    println!("{}", boxed.value.len() + boxed.turns as usize);
    drop(boxed);
    let cell = RefCell::new([4u8, 5]);
    let mut guard: RefMut<'_, [u8]> = cell.borrow_mut();
    guard.swap(0, 1);
    drop(guard);
    println!("{:?}", cell.borrow());
    let lock: &RwLock<[u8]> = &RwLock::new([7u8, 8]);
    if let Ok(mut written) = lock.write() {
        written.fill(6);
    }
    println!("{lock:?}");
}

fn by_value() {
    let cell: Cell<Box<u32>> = Cell::new(Box::new(5));
    let object: Cell<Box<dyn Debug>> = cell;
    println!("{:?}", object.replace(Box::new("other")));
    println!("{:?}", object.into_inner());
    let held: RefCell<Rc<u32>> = RefCell::new(Rc::new(8));
    let object: RefCell<Rc<dyn Debug>> = held;
    println!("{object:?}");
}

fn raw_pointers() {
    let mut wrapped = Wrap {
        turns: 1,
        value: Tally { made: 60 },
    };
    let pointer: *mut Wrap<Tally> = &mut wrapped;
    let object: *mut Wrap<dyn Counter> = pointer;
    // SAFETY: `wrapped` lives past every use of the pointers to it, which no reference overlaps.
    unsafe {
        (*object).turns = 8;
        (*object).value.count();
        println!("{} {}", (*pointer).turns, (*pointer).value.made);
    }
    let cell = RefCell::new(Tally { made: 70 });
    let pointer: *const RefCell<dyn Counter> = &raw const cell;
    // SAFETY: `cell` lives past this block and is only borrowed through it.
    unsafe {
        (*pointer).borrow_mut().count();
    }
    println!("{}", cell.borrow().made);
    println!(
        "{}",
        (std::ptr::null::<Wrap<Tally>>() as *const Wrap<dyn Counter>).is_null()
    );
}

pub fn main() {
    nested();
    println!("--");
    supertraits();
    println!("--");
    if let Err(error) = streams() {
        println!("{error}");
    }
    println!("--");
    iterators();
    println!("--");
    futures();
    println!("--");
    functions();
    println!("--");
    slices();
    println!("--");
    by_value();
    println!("--");
    raw_pointers();
}
