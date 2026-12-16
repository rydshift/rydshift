//! Cells across the boundary. A `Cell` or a `RefCell` the program lends, or that is in an
//! allocation both sides share, is one cell: its value is in the island, under a number the side
//! that first wrote it gave it, and the program reads and changes it there (`answer_cell`). One
//! handed over or given is the other side's alone, and crosses as what it holds.
//!
//! A cell is written as its number, and after it, where the number is new to the side that reads
//! it, what the cell holds. Number 0 is a cell that moves. What the number names is found once the
//! value the cell is in is where it stays: `Forget::walk` visits the cells of a value in the order
//! they were read, and gives each its address. A value lent again while its cells are is the one
//! lent already, so each cell stays one.
//!
//! A `RefCell` the program lends while it borrows it is borrowed as often here, by guards the
//! program lets go of. What it holds is lent as it is then, its cells by numbers of their own, and
//! stays the program's: until its last borrow is over, as it may change only then (`Act::Keep`).
//!
//! Once the loan of a cell is over, what it holds goes home: it is written among the news the host
//! reads after the call (`answer_news`), and the cell is the program's own again.
//!
//! A value the island keeps that may change through a shared reference is numbered the same way,
//! by its address: the host's address leads to where it is as long as what holds it is here
//! (`homes.rs`), and it goes back home with what the function left of it.

use crate::__rydshift_extern_core::{any::TypeId, marker::PhantomData, mem, ptr};
use crate::__rydshift_extern_std::cell::{Cell, RefCell};
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{thread_local, vec::Vec};

use super::handle::{self, Address, Placed};
use super::homes::{Home, Leaving};
use super::shared::is_showing;
use super::{Decode, Encode, Fault, Forget, Give, Input, Malformed, TooLong};

mod acts;
mod kinds;
mod walk;

use self::acts::{Act, Celled, Guard};
pub use self::walk::{Reading, Walker, place, place_elements};

/// The numbers the program gives have this bit clear, and those the island gives have it set.
const ISLAND_NUMBER: u64 = 1 << 63;

/// The number of a value the island keeps is its address with this bit set.
const KEPT_NUMBER: u64 = 1 << 62;

/// A type by its name's identity, whatever it borrows: nothing is read through it.
pub fn type_of<Named: ?Sized>() -> TypeId {
    trait Identified {
        fn identity(&self) -> TypeId
        where
            Self: 'static;
    }
    impl<Named: ?Sized> Identified for PhantomData<Named> {
        fn identity(&self) -> TypeId
        where
            Self: 'static,
        {
            TypeId::of::<Named>()
        }
    }
    let marker = PhantomData::<Named>;
    let identified: &dyn Identified = &marker;
    // SAFETY: only the lifetime of the object changes, and `identity` reads nothing of a value.
    let identified: &(dyn Identified + 'static) = unsafe { mem::transmute(identified) };
    identified.identity()
}

type Acting =
    unsafe fn(*const (), Act, &mut Vec<Guard>, &mut Input<'_>, &mut Vec<u8>) -> Result<(), Fault>;

type Borrowing = unsafe fn(*const (), i32) -> Vec<Guard>;

type Homing = unsafe fn(*const (), Vec<Guard>, &mut Vec<u8>) -> Result<(), TooLong>;

/// What a number names.
enum Numbered {
    Cell {
        act: Acting,
        borrow: Borrowing,
        go_home: Homing,
    },
    /// A value the island keeps, and the box it goes back to.
    Kept(Home),
}

struct Entry {
    /// The borrows the program held as it lent the cell, until the guards that count them are made.
    borrows: i32,
    /// How many cells of what it holds have numbers of their own, which were read before its own,
    /// and those numbers.
    inner: usize,
    holds: Vec<u64>,
    /// Where the program holds the values the island keeps that are in it, which the program gives
    /// up only once its borrow is over.
    homes: Vec<Home>,
    /// Where the cell is, once the value it is in is where it stays.
    at: Option<usize>,
    kind: TypeId,
    numbered: Numbered,
    guards: Vec<Guard>,
    /// The values whose first cell this is, by type: the cell itself, and what holds it.
    holders: Vec<(TypeId, usize)>,
}

impl Entry {
    fn of<Kind: Celled>(at: Option<usize>) -> Self {
        Entry::new::<Kind>(
            at,
            Numbered::Cell {
                act: Kind::act,
                borrow: Kind::borrowed,
                go_home: Kind::go_home,
            },
        )
    }

    fn new<Kind>(at: Option<usize>, numbered: Numbered) -> Self {
        Entry {
            borrows: 0,
            inner: 0,
            holds: Vec::new(),
            homes: Vec::new(),
            at,
            kind: type_of::<Kind>(),
            numbered,
            guards: Vec::new(),
            holders: Vec::new(),
        }
    }
}

#[derive(Default)]
struct Cells {
    entries: BTreeMap<u64, Entry>,
    /// The number of each cell by where it is, as a cell and what it holds may be at one address.
    numbers: BTreeMap<(usize, TypeId), u64>,
    /// The numbers read of cells whose values are not where they stay yet.
    read: Vec<u64>,
    /// What went home and the host has not read: each a number, then what the cell holds.
    news: Vec<u8>,
    next: u64,
}

thread_local! {
    // A cell is never reached from a thread but its own.
    static CELLS: RefCell<Cells> = RefCell::new(Cells::default());
    /// Whether what a cell holds went home, so that letting go of the cell leaves it.
    static EMPTIED: Cell<bool> = const { Cell::new(false) };
}

fn with_cells<Answer>(body: impl FnOnce(&mut Cells) -> Answer) -> Answer {
    CELLS.with(|cells| body(&mut cells.borrow_mut()))
}

/// Lets go with `body` of values whose cells hold nothing anymore.
fn emptied<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Puts back what was said before, however the body ends.
    struct Before(bool);
    impl Drop for Before {
        fn drop(&mut self) {
            EMPTIED.set(self.0);
        }
    }
    let _before = Before(EMPTIED.replace(true));
    body()
}

/// How a cell crosses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Loan {
    Moved,
    Lent,
}

/// Reads a cell: what it holds, through `read`, where it moves or its number is new here. One that
/// is in the island already is read as its bits, which stand for it until the value they are in
/// is found to be the one that holds it, and are never dropped.
fn take<Kind: Celled>(
    input: &mut Input<'_>,
    read: impl FnOnce(&mut Input<'_>, Loan) -> Result<(Kind, i32), Malformed>,
) -> Result<Kind, Malformed> {
    let number = u64::decode(input)?;
    if number == 0 {
        return read(input, Loan::Moved).map(|(cell, _)| cell);
    }
    let is_new = bool::decode(input)?;
    let known = with_cells(|cells| {
        let entry = cells.entries.get(&number)?;
        (entry.kind == type_of::<Kind>()).then_some(entry.at)?
    });
    let cell = match (is_new, known) {
        (true, None) => {
            let (reading, leaving) = (Reading::begin(), Leaving::begin());
            let (cell, borrows) = read(input, Loan::Lent)?;
            with_cells(|cells| {
                let mut entry = Entry::of::<Kind>(None);
                entry.borrows = borrows;
                entry.homes = leaving.left();
                let inner = cells.read.get(reading.0..).unwrap_or_default();
                entry.inner = inner.len();
                entry.holds = inner.to_vec();
                cells.entries.insert(number, entry);
            });
            cell
        }
        // SAFETY: the cell is live, as its loan is not over, and is of this type.
        (false, Some(at)) => unsafe { ptr::read(ptr::with_exposed_provenance::<Kind>(at)) },
        (true, Some(_)) | (false, None) => return Err(Malformed::Cell),
    };
    with_cells(|cells| cells.read.push(number));
    Ok(cell)
}

/// The value the host holds at `address`, as its bits, which may change where what holds it is
/// until it goes back home.
///
/// # Safety
///
/// As for `handle::copied`.
pub(super) unsafe fn read_kept<Value>(address: Address) -> Value {
    // SAFETY: the caller's promise; a value lent already is where its entry says.
    let (home, value) = unsafe {
        (
            Home::of(Placed::<Value>::at(address)),
            handle::copied(address),
        )
    };
    let number = wide(address.0) | KEPT_NUMBER;
    with_cells(|cells| {
        match cells.entries.get(&number) {
            Some(_) => mem::forget(home),
            None => {
                let entry = Entry::new::<Value>(None, Numbered::Kept(home));
                cells.entries.insert(number, entry);
            }
        }
        cells.read.push(number);
    });
    value
}

fn wide(address: usize) -> u64 {
    u64::try_from(address).unwrap_or(u64::MAX)
}

/// The address the host holds the value of `Value`'s type at `at` by, where it is not home.
pub(super) fn home_at<Value: ?Sized>(at: usize) -> Option<usize> {
    with_cells(|cells| {
        if cells.numbers.is_empty() {
            return None;
        }
        let number = cells.numbers.get(&(at, type_of::<Value>()))?;
        usize::try_from(number ^ KEPT_NUMBER)
            .ok()
            .filter(|_| number & KEPT_NUMBER != 0 && number & ISLAND_NUMBER == 0)
    })
}

/// Writes a cell the program goes on sharing as its number, and one that moves through `moved`.
fn give<Kind: Celled>(
    cell: &Kind,
    output: &mut Vec<u8>,
    moved: impl FnOnce(&mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    if !is_showing() {
        0_u64.encode(output)?;
        return moved(output);
    }
    let at = ptr::from_ref(cell).expose_provenance();
    let key = (at, type_of::<Kind>());
    with_cells(|cells| match cells.numbers.get(&key) {
        Some(number) => *number,
        None => {
            cells.next = cells.next.wrapping_add(1) & !ISLAND_NUMBER;
            let number = cells.next | ISLAND_NUMBER;
            let mut entry = Entry::of::<Kind>(Some(at));
            entry.holders.push((type_of::<Kind>(), at));
            cells.entries.insert(number, entry);
            cells.numbers.insert(key, number);
            number
        }
    })
    .encode(output)
}

/// Lets go of a value read again of one that is lent already, whose cells are not its own.
pub fn discard<Value: Forget>(value: Value) {
    emptied(|| value.forget());
}

/// Sends home what the cells of `numbers` hold, and lets go of what they are in with `body`.
pub fn over<Answer>(numbers: Vec<u64>, body: impl FnOnce() -> Answer) -> Answer {
    if numbers.is_empty() {
        return body();
    }
    for number in numbers {
        let Some(entry) = forgotten(number) else {
            continue;
        };
        // What the cell holds still is the program's, and goes on where the program holds it.
        mem::forget(entry.homes);
        let go_home = match entry.numbered {
            Numbered::Cell { go_home, .. } => go_home,
            // The loan is over, so nothing reads the value where it was.
            Numbered::Kept(home) => {
                home.settle();
                continue;
            }
        };
        let Some(at) = entry.at else {
            continue;
        };
        let mut written = Vec::new();
        // SAFETY: the cell is where the walk found it, and its loan is over.
        let sent = number.encode(&mut written).and_then(|()| unsafe {
            go_home(ptr::with_exposed_provenance(at), entry.guards, &mut written)
        });
        if sent.is_ok() {
            with_cells(|cells| cells.news.append(&mut written));
        }
    }
    emptied(body)
}

/// Takes a cell out of those the program reaches by number.
fn forgotten(number: u64) -> Option<Entry> {
    with_cells(|cells| {
        let entry = cells.entries.remove(&number)?;
        if let Some(at) = entry.at {
            cells.numbers.remove(&(at, entry.kind));
        }
        Some(entry)
    })
}

/// Forgets the cells of `numbers`, which hold nothing the program reaches by number anymore.
pub fn forget_all(numbers: &[u64]) {
    for number in numbers {
        // A borrow the program has still is one it leaked.
        if let Some(entry) = forgotten(*number) {
            mem::forget(entry.guards);
        }
    }
}

/// What the support's export `cell_act` answers: the host wrote a cell's number, what it asks of
/// it and what that takes, and is told whether the cell is still lent, then the answer.
pub fn answer_cell(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let number = u64::decode(&mut input)?;
    let act = Act::decode(&mut input)?;
    let found = with_cells(|cells| {
        let entry = cells.entries.get_mut(&number)?;
        let Numbered::Cell { act, .. } = entry.numbered else {
            return None;
        };
        Some((entry.at?, act, mem::take(&mut entry.guards)))
    });
    let Some((at, acting, mut guards)) = found else {
        false.encode(output)?;
        return Ok(());
    };
    true.encode(output)?;
    if act == Act::Keep {
        kept_by(number);
    }
    // SAFETY: the cell is where the walk found it, and lives while its entry does.
    let acted = unsafe {
        acting(
            ptr::with_exposed_provenance(at),
            act,
            &mut guards,
            &mut input,
            output,
        )
    };
    with_cells(|cells| {
        if let Some(entry) = cells.entries.get_mut(&number) {
            entry.guards = guards;
        }
    });
    acted?;
    Ok(input.finish()?)
}

/// Forgets the cells of what cell `number` holds, which the program has no more reference to.
fn kept_by(number: u64) {
    let inner = with_cells(|cells| {
        let entry = cells.entries.get_mut(&number)?;
        entry.inner = 0;
        Some((mem::take(&mut entry.holds), mem::take(&mut entry.homes)))
    });
    let (inner, homes) = inner.unwrap_or_default();
    forget_all(&inner);
    drop(homes);
}

/// What the support's export `cell_news` answers: what went home since the host last asked.
pub fn answer_news(_input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    output.append(&mut with_cells(|cells| mem::take(&mut cells.news)));
    Ok(())
}
