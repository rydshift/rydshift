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
//! An atomic, a lock or a `OnceLock` is one cell the same way, which another thread may reach
//! meanwhile: what a number names is the island's whatever thread asks, and the borrows a thread
//! holds of one, such as the guard of a lock, are that thread's own (`Celled::SHARED`). It goes
//! home once no call that reaches it is running (`loans.rs`).
//!
//! A value the island keeps that may change through a shared reference is numbered the same way,
//! by its address: the host's address leads to where it is as long as what holds it is here
//! (`homes.rs`), and it goes back home with what the function left of it.

use crate::__rydshift_extern_core::{any::TypeId, marker::PhantomData, mem, ptr};
use crate::__rydshift_extern_std::cell::{Cell, RefCell};
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{thread_local, vec::Vec};

use super::homes::{Home, Leaving};
use super::shared::is_showing;
use super::{Decode, Encode, Fault, Forget, Give, Input, Malformed, TooLong};

mod acts;
pub(super) mod adopted;
mod atomics;
mod foreign;
pub mod homeward;
pub(super) mod kept;
mod kinds;
mod loans;
mod locks;
mod once;
pub mod referred;
mod walk;

use self::acts::{Act, Celled, Guard};
use self::loans::Orphan;
pub use self::loans::{Sent, send_home};
pub use self::walk::{Reading, Walker, place, place_elements};

/// The numbers the program gives have this bit clear, and those the island gives have it set.
const ISLAND_NUMBER: u64 = 1 << 63;

/// The number of a value the island keeps is its address with this bit set.
const KEPT_NUMBER: u64 = 1 << 62;

/// What follows a cell's number where another crate's island has it (`foreign.rs`).
const FOREIGN: u8 = 2;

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
    /// Whether another thread may reach it, which holds borrows of its own (`Celled::SHARED`).
    shared: bool,
    /// The values whose first cell this is, by type: the cell itself, and what holds it.
    holders: Vec<(TypeId, usize)>,
    /// How many calls of other threads' reach it besides the one that lent it, and what that one
    /// left to let go of once they are over (`loans.rs`).
    loans: u32,
    orphan: Option<Orphan>,
    /// Where the cell is another crate's island's, the values it is the first cell of there, by
    /// the bits of their types' identities (`foreign.rs`).
    foreign: Option<Vec<(u128, usize)>>,
}

impl Entry {
    fn of<Kind: Celled>(at: Option<usize>) -> Self {
        let mut entry = Entry::new::<Kind>(
            at,
            Numbered::Cell {
                act: Kind::act,
                borrow: Kind::borrowed,
                go_home: Kind::go_home,
            },
        );
        entry.shared = Kind::SHARED;
        entry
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
            shared: false,
            holders: Vec::new(),
            loans: 0,
            orphan: None,
            foreign: None,
        }
    }

    /// The borrows of the cell that the calling thread holds.
    fn guards(&mut self, number: u64) -> Vec<Guard> {
        if self.shared {
            with_local(|local| local.guards.remove(&number).unwrap_or_default())
        } else {
            mem::take(&mut self.guards)
        }
    }

    /// Keeps `guards` as the borrows of the cell the calling thread holds.
    fn hold(&mut self, number: u64, guards: Vec<Guard>) {
        if !self.shared {
            self.guards = guards;
        } else if !guards.is_empty() {
            with_local(|local| local.guards.insert(number, guards));
        }
    }
}

struct Cells {
    entries: BTreeMap<u64, Entry>,
    /// The number of each cell by where it is, as a cell and what it holds may be at one address.
    numbers: BTreeMap<(usize, TypeId), u64>,
    next: u64,
}

// SAFETY: an entry is reached through its number, which the program gives only the thread that
// lent it unless its kind is `Sync` (`Celled::SHARED`), whose borrows stay with the thread that
// made them (`Local::guards`).
unsafe impl Send for Cells {}

/// What one thread reads and sends home of the cells, and the borrows it holds of shared ones.
#[derive(Default)]
struct Local {
    /// The numbers read of cells whose values are not where they stay yet.
    read: Vec<u64>,
    /// What went home and the host has not read: each a number, then what the cell holds.
    news: Vec<u8>,
    guards: BTreeMap<u64, Vec<Guard>>,
}

impl Drop for Local {
    fn drop(&mut self) {
        // The cell a borrow left as the thread ends was let go of, or is held for good.
        mem::forget(mem::take(&mut self.guards));
    }
}

static CELLS: Mutex<Cells> = Mutex::new(Cells {
    entries: BTreeMap::new(),
    numbers: BTreeMap::new(),
    next: 0,
});

thread_local! {
    static LOCAL: RefCell<Local> = RefCell::new(Local::default());
    /// Whether what a cell holds went home, so that letting go of the cell leaves it.
    static EMPTIED: Cell<bool> = const { Cell::new(false) };
}

fn with_cells<Answer>(body: impl FnOnce(&mut Cells) -> Answer) -> Answer {
    // What a panic left of the map is whole: no step of it panics halfway.
    body(&mut CELLS.lock().unwrap_or_else(PoisonError::into_inner))
}

fn with_local<Answer>(body: impl FnOnce(&mut Local) -> Answer) -> Answer {
    LOCAL.with(|local| body(&mut local.borrow_mut()))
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
        return referred::celled(|| read(input, Loan::Moved)).map(|(cell, _)| cell);
    }
    let is_new = match u8::decode(input)? {
        0 => false,
        1 => true,
        FOREIGN => return foreign::read_foreign::<Kind>(input, number),
        _ => return Err(Malformed::Cell),
    };
    let known = with_cells(|cells| {
        let entry = cells.entries.get(&number)?;
        (entry.kind == type_of::<Kind>()).then_some(entry.at)?
    });
    let cell = match (is_new, known) {
        (true, None) => {
            let (reading, leaving) = (Reading::begin(), Leaving::begin());
            let noting = adopted::Noting::begin();
            let (cell, borrows) = referred::celled(|| read(input, Loan::Lent))?;
            let inner =
                with_local(|local| local.read.get(reading.0..).unwrap_or_default().to_vec());
            with_cells(|cells| {
                let mut entry = Entry::of::<Kind>(None);
                entry.borrows = borrows;
                entry.homes = leaving.left();
                entry.inner = inner.len();
                entry.holds = inner;
                cells.entries.insert(number, entry);
            });
            noting.held_by(number);
            cell
        }
        // SAFETY: the cell is live, as its loan is not over, and is of this type.
        (false, Some(at)) => unsafe { ptr::read(ptr::with_exposed_provenance::<Kind>(at)) },
        (true, Some(_)) | (false, None) => return Err(Malformed::Cell),
    };
    with_local(|local| local.read.push(number));
    Ok(cell)
}

/// Writes a cell the program goes on sharing as its number, and one that moves through `moved`.
fn give<Kind: Celled>(
    cell: &Kind,
    output: &mut Vec<u8>,
    moved: impl FnOnce(&mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    if !is_showing() {
        0_u64.encode(output)?;
        return referred::celled(|| moved(output));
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

/// Sends home what the cells of `numbers` hold, and lets go of what they are in with `body`: once
/// no other call reaches any of them (`loans.rs`).
pub fn over(numbers: Vec<u64>, body: impl FnOnce() + 'static) {
    if numbers.is_empty() {
        return body();
    }
    send_home(numbers).leave(body);
}

/// Writes `number`, a place the program lent to change, and what `write` writes of it, among the
/// news: what borrowed it is gone.
pub(super) fn went_home(number: u64, write: impl FnOnce(&mut Vec<u8>) -> Result<(), TooLong>) {
    let mut written = Vec::new();
    // Written before the news is reached, as what it holds may be cells of its own.
    match number
        .encode(&mut written)
        .and_then(|()| write(&mut written))
    {
        Ok(()) => with_local(|local| local.news.append(&mut written)),
        Err(TooLong(_)) => unwritten_news(),
    }
}

/// Ends the program where what went home cannot be written among the news: the program would go
/// on with what the island no longer holds, so nothing may unwind past it.
fn unwritten_news() -> ! {
    use crate::__rydshift_extern_std::io::Write;
    // A report standard error refuses has nowhere else to go.
    let _unheard = crate::__rydshift_extern_std::io::stderr()
        .write_all(b"rydshift: what a cell holds is too long to go home\n");
    crate::__rydshift_extern_std::process::abort()
}

/// Writes cell `number` and what it holds, which goes home as its loan is over.
fn sent_home(number: u64, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let Some(mut entry) = forgotten(number) else {
        return Ok(());
    };
    // Another crate's island keeps it, and sends it home.
    if entry.foreign.is_some() {
        return Ok(());
    }
    let guards = entry.guards(number);
    // What the cell holds still is the program's, and goes on where the program holds it.
    mem::forget(entry.homes);
    let go_home = match entry.numbered {
        Numbered::Cell { go_home, .. } => go_home,
        // The loan is over, so nothing reads the value where it was.
        Numbered::Kept(home) => {
            home.settle();
            return Ok(());
        }
    };
    let Some(at) = entry.at else {
        return Ok(());
    };
    let mut written = Vec::new();
    number.encode(&mut written)?;
    // SAFETY: the cell is where the walk found it, and its loan is over.
    referred::celled(|| unsafe {
        go_home(ptr::with_exposed_provenance(at), guards, &mut written)
    })?;
    output.append(&mut written);
    Ok(())
}

/// Takes a cell out of those the program reaches by number.
fn forgotten(number: u64) -> Option<Entry> {
    adopted::forgotten(number);
    with_cells(|cells| {
        let entry = cells.entries.remove(&number)?;
        // Another number may name what is there: one another crate's island lent this one.
        if let Some(at) = entry
            .at
            .filter(|at| cells.numbers.get(&(*at, entry.kind)) == Some(&number))
            .filter(|at| !homeward::deferred((*at, entry.kind), number))
        {
            cells.numbers.remove(&(at, entry.kind));
        }
        Some(entry)
    })
}

/// Forgets the cells of `numbers`, which hold nothing the program reaches by number anymore.
pub fn forget_all(numbers: &[u64]) {
    for number in numbers {
        // A borrow the program has still is one it leaked.
        if let Some(mut entry) = forgotten(*number) {
            mem::forget(entry.guards(*number));
        }
    }
}

/// What the support's export `cell_act` answers: the host wrote a cell's number, what it asks of
/// it and what that takes, and is told whether the cell is still lent, then the answer.
pub fn answer_cell(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let number = u64::decode(&mut input)?;
    let act = Act::decode(&mut input)?;
    if act == Act::Where {
        let live = with_cells(|cells| cells.entries.contains_key(&number));
        live.encode(output)?;
        if live {
            foreign::answer_where(number, output)?;
        }
        return Ok(input.finish()?);
    }
    if loans::answered(number, act, output)? {
        return Ok(input.finish()?);
    }
    let found = with_cells(|cells| {
        let entry = cells.entries.get_mut(&number)?;
        let Numbered::Cell { act, .. } = entry.numbered else {
            return None;
        };
        let at = entry.at?;
        Some((at, act, entry.guards(number)))
    });
    let Some((at, acting, mut guards)) = found else {
        // The borrows this thread held of a cell that went home are of what is not there.
        with_local(|local| local.guards.remove(&number)).map(mem::forget);
        false.encode(output)?;
        return Ok(());
    };
    true.encode(output)?;
    if act == Act::Keep {
        kept_by(number);
    }
    // SAFETY: the cell is where the walk found it, and lives while its entry does.
    let acted = referred::celled(|| unsafe {
        acting(
            ptr::with_exposed_provenance(at),
            act,
            &mut guards,
            &mut input,
            output,
        )
    });
    let kept = with_cells(|cells| match cells.entries.get_mut(&number) {
        Some(entry) => {
            entry.hold(number, guards);
            None
        }
        None => Some(guards),
    });
    // The cell went home while it was asked of, and what was borrowed of it is gone.
    kept.map(mem::forget);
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
    adopted::kept(number, &inner);
    forget_all(&inner);
    drop(homes);
}

/// What the support's export `cell_news` answers: what went home since the host last asked.
pub fn answer_news(_input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    referred::send_home();
    output.append(&mut with_local(|local| mem::take(&mut local.news)));
    Ok(())
}
