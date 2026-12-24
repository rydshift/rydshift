//! Shared allocations across the boundary: an `Arc` or an `Rc` whose value crosses as bytes is
//! one allocation that the program and the island both hold, by a link either side names it by.
//! Each side keeps a copy of the value, and the island holds a phantom strong or weak reference
//! for each one the program holds, so the counts, `get_mut` and the drop are Rust's: the side
//! that lets go of the last strong reference drops the value, and the other lets go of its copy
//! without a destructor. A value changes only through its one strong reference, so a side that
//! holds a strong reference holds the value as it is. The program writes the value once, as the
//! island first reads the link, and takes an allocation it changes the value of back as its own;
//! the island writes it each time, which a program that holds no strong reference reads over its
//! copy.
//!
//! The program tells the island each reference it makes or lets go of, one at a time, and a
//! reference it hands over is one of the phantoms: told in any order, the changes come to the
//! same counts, so a thread that hands a reference over while another clones one is counted
//! as Rust counts it.
//!
//! A reference behind a shared reference is shown: written as one given is, with no phantom
//! handed over, as the program reads it without holding any of it. The island keeps where its
//! value is, which a reference the program makes of it is made of while the program holds no
//! other and none is lent: the program then asks through the shown reference, so it lives.
//!
//! The cells, other shared allocations and values the island keeps that a value holds move into the
//! island's copy as it is first shared: the program reaches the cells by number (`cells.rs`), and
//! counts none of the references while the copy holds them. Where the
//! program then lets go of the last strong reference, the island gives it the parts back. A reference
//! may be inside the value it points to, so the allocation is made before the value is read.

use crate::__rydshift_extern_std::any::Any;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Condvar, Mutex, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, convert::TryFrom, thread_local, vec::Vec};

use super::held::Parted;
use super::kept::Keeps;
use super::located::Target;
use super::{Decode, Encode, Fault, Input, Malformed, TooLong};

/// The links the program makes have this bit clear, and those the island makes have it set.
const ISLAND_LINK: u64 = 1 << 63;

/// A reference the program made or let go of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    RetainStrong,
    ReleaseStrong,
    RetainWeak,
    ReleaseWeak,
    /// One lent to the island is the island's from now on.
    HandStrong,
    HandWeak,
}

impl Change {
    /// The change a number names.
    fn of(number: u8) -> Result<Self, Malformed> {
        match number {
            0 => Ok(Change::RetainStrong),
            1 => Ok(Change::ReleaseStrong),
            2 => Ok(Change::RetainWeak),
            3 => Ok(Change::ReleaseWeak),
            4 => Ok(Change::HandStrong),
            5 => Ok(Change::HandWeak),
            _ => Err(Malformed::Shared),
        }
    }
}

/// The changes the program told of a link it made before the island read the reference it
/// handed over: the strong and weak references made, less those let go of.
#[derive(Clone, Copy, Default, Debug)]
struct Pending {
    strong: i64,
    weak: i64,
}

impl Pending {
    fn changed(&mut self, change: Change) {
        match change {
            Change::RetainStrong => self.strong = self.strong.saturating_add(1),
            Change::ReleaseStrong => self.strong = self.strong.saturating_sub(1),
            Change::RetainWeak => self.weak = self.weak.saturating_add(1),
            Change::ReleaseWeak => self.weak = self.weak.saturating_sub(1),
            // Nothing lent is handed over before it is read.
            Change::HandStrong | Change::HandWeak => {}
        }
    }

    /// The references the program holds, of `strong` and `weak` it held as it handed one over.
    fn held(self, strong: u64, weak: u64) -> Result<(usize, usize), Malformed> {
        let counted = |held: u64, changed: i64| {
            held.checked_add_signed(changed)
                .ok_or(Malformed::Shared)
                .and_then(narrow)
        };
        Ok((counted(strong, self.strong)?, counted(weak, self.weak)?))
    }
}

/// What a link holds for the program, of a type only its codec names.
trait Linked: Any {
    fn as_any(&mut self) -> &mut dyn Any;

    /// Whether a thread is reading the value, so what the program holds is not counted yet.
    fn is_reading(&self) -> bool;

    /// Holds one reference more or fewer for the program, and gives the strong one it let go of.
    fn change(&mut self, change: Change) -> Result<Option<Released>, Malformed>;

    /// The path of parts to `target` in the value, where the link reaches it and it is there.
    fn located(&self, target: Target) -> Option<Vec<u32>>;

    /// The allocation's strong and weak counts.
    fn counts(&self) -> (usize, usize);

    /// Makes a strong reference for the program of one of its weak ones: false where no strong
    /// reference is left. The program's copy is the value as it is, as no side changes a value
    /// a weak reference is left to.
    fn upgrade(&mut self) -> bool;

    /// Writes the value of a strong reference the program holds, shown.
    fn written(&self) -> Option<Writing>;

    /// Forgets where the value was, and gives the numbers of the cells that were in it and what
    /// the value kept of the calls that gave it, which outlives the value.
    fn emptied(&mut self) -> (Vec<u64>, Keeps);

    /// Does `act` of the allocation another crate's island is lent or handed (`foreign.rs`).
    fn foreign(&mut self, act: foreign::Act, input: &mut Input<'_>) -> Result<Vec<u8>, Malformed>;
}

/// Lets go of a strong reference the program let go of, once the links are no longer locked, as
/// its value may hold others: true where it was the allocation's last, so the program drops its
/// copy of the value, or the parts it is given back.
type Released = Box<dyn FnOnce(Parted<'_>) -> Result<bool, TooLong>>;

/// Writes a value, once the links are no longer locked.
type Writing = Box<dyn FnOnce(&mut Vec<u8>) -> Result<(), TooLong>>;

/// A link, held where any thread reaches it.
struct Entry(Box<dyn Linked>);

// SAFETY: Rust keeps an `Rc`, and an `Arc` of what is not `Send` and `Sync`, on one thread, and
// translated code keeps it there, so the host reaches such a link only from that thread.
unsafe impl Send for Entry {}

#[derive(Default)]
struct Links {
    entries: BTreeMap<u64, Entry>,
    /// The link of each allocation held, by where its value is.
    addresses: BTreeMap<usize, u64>,
    /// What the program told of each link it made that the island has not read yet: the
    /// reference handed over is not read yet either, so no change is the last.
    pending: BTreeMap<u64, Pending>,
    /// The number of the next link the island makes.
    next: u64,
    /// How many references are lent uncounted to each allocation another crate's island shares
    /// with the program, by where its value is (`foreign.rs`).
    foreign: BTreeMap<(usize, foreign::Counted), usize>,
}

// A link stays once it holds nothing for the program, as the island may still hold the
// allocation, lent to a call it gives back. Its address is taken again only once the allocation
// is freed, and the program, holding nothing of it, tells the link taken again from a new one
// by nothing.
impl Links {
    /// A link the island makes, never one the program makes.
    fn make(&mut self) -> u64 {
        let link = self.next | ISLAND_LINK;
        self.next = self.next.wrapping_add(1) & !ISLAND_LINK;
        link
    }

    /// Holds `held` as link `number`, of the allocation whose value is at `at`.
    fn name(&mut self, number: u64, at: usize, held: Entry) {
        if let Some(freed) = self.addresses.insert(at, number) {
            self.entries.remove(&freed);
        }
        self.entries.insert(number, held);
    }
}

static LINKS: Mutex<Option<Links>> = Mutex::new(None);

/// Told each time the value of a link is read, which another thread that was handed a reference by
/// the link alone waits for.
static READ: Condvar = Condvar::new();

thread_local! {
    /// How deep the values being written are behind shared references.
    static SHOWING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Writes what `body` writes as what the island shows the program by a shared reference: a
/// shared allocation in it is the island's still, which the program reads without holding.
pub fn showing<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Lowers the depth as the write ends, however it ends.
    struct Shown;
    impl Drop for Shown {
        fn drop(&mut self) {
            SHOWING.with(|depth| depth.set(depth.get().saturating_sub(1)));
        }
    }
    SHOWING.with(|depth| depth.set(depth.get().saturating_add(1)));
    let _shown = Shown;
    body()
}

pub fn is_showing() -> bool {
    SHOWING.with(|depth| depth.get() > 0)
}

/// The links, whole even where a holder panicked, as each change to them is made whole.
fn with_links<Answer>(body: impl FnOnce(&mut Links) -> Answer) -> Answer {
    let mut links = LINKS.lock().unwrap_or_else(PoisonError::into_inner);
    body(links.get_or_insert_with(Links::default))
}

/// `body` of the links once it answers, waiting for another thread to read a link this one was
/// handed first.
fn with_links_once<Answer>(mut body: impl FnMut(&mut Links) -> Option<Answer>) -> Answer {
    let mut links = LINKS.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        if let Some(answer) = body(links.get_or_insert_with(Links::default)) {
            return answer;
        }
        links = READ.wait(links).unwrap_or_else(PoisonError::into_inner);
    }
}

/// The link of the allocation the program shares whose value `target` is, or is a part of, and the
/// path of parts to it there.
pub(super) fn located(target: Target) -> Option<(u64, Vec<u32>)> {
    with_links(|links| {
        links
            .entries
            .iter()
            .find_map(|(link, entry)| Some((*link, entry.0.located(target)?)))
    })
}

fn wide(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

fn narrow(value: u64) -> Result<usize, Malformed> {
    usize::try_from(value).map_err(|_| Malformed::Shared)
}

mod aliased;
mod foreign;
mod link;
mod pointers;
pub mod weak;

/// What the support's export `shared_hold` answers: the host wrote a link, a reference the
/// program made or let go of and whether the value has parts to give back, and is told whether
/// that let go of the allocation's last strong reference, then the value where it has.
pub fn answer_hold(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    let act = u8::decode(&mut input)?;
    if let Some(act) = foreign::Act::of(act) {
        let written = with_links(|links| match links.entries.get_mut(&link) {
            Some(entry) if !entry.0.is_reading() => entry.0.foreign(act, &mut input),
            _ => Err(Malformed::Shared),
        })?;
        input.finish()?;
        output.extend(written);
        return Ok(());
    }
    let change = Change::of(act)?;
    let has_parts = bool::decode(&mut input)?;
    input.finish()?;
    let released = with_links(|links| match links.entries.get_mut(&link) {
        Some(entry) if !entry.0.is_reading() => entry.0.change(change),
        // The program made the link and has not handed its reference over yet.
        _ if link & ISLAND_LINK == 0 => {
            links.pending.entry(link).or_default().changed(change);
            Ok(None)
        }
        _ => Err(Malformed::Shared),
    })?;
    let Some(released) = released else {
        return Ok(false.encode(output)?);
    };
    let mut parts = Vec::new();
    let last = released(if has_parts {
        Parted::Given(&mut parts)
    } else {
        Parted::Forgotten
    })?;
    if last {
        let emptied = with_links(|links| {
            let entry = links.entries.get_mut(&link);
            entry.map(|entry| entry.0.emptied())
        });
        let (cells, keeps) = emptied.unwrap_or_default();
        super::cells::forget_all(&cells);
        drop(keeps);
    }
    last.encode(output)?;
    output.append(&mut parts);
    Ok(())
}

/// What the support's export `shared_counts` answers: the strong and weak counts of the
/// allocation of the link the host wrote.
pub fn answer_counts(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    input.finish()?;
    let (strong, weak) = with_links_once(|links| match links.entries.get(&link) {
        Some(entry) => (!entry.0.is_reading()).then(|| entry.0.counts()),
        // Another thread wrote the link, and has not read it yet.
        None => (link & ISLAND_LINK != 0).then_some((0, 0)),
    });
    wide(strong).encode(output)?;
    Ok(wide(weak).encode(output)?)
}

/// What the support's export `shared_upgrade` answers: the host wrote a link and whether it has
/// no copy of the value, and is told whether a weak reference of the program's to the allocation
/// upgrades, then the value where it asked for it.
pub fn answer_upgrade(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    let wants_value = bool::decode(&mut input)?;
    input.finish()?;
    let written = with_links_once(|links| match links.entries.get_mut(&link) {
        Some(entry) if entry.0.is_reading() => None,
        Some(entry) => Some(entry.0.upgrade().then(|| entry.0.written())),
        None => (link & ISLAND_LINK != 0).then_some(None),
    });
    written.is_some().encode(output)?;
    if let (Some(Some(written)), true) = (written, wants_value) {
        showing(|| written(output))?;
    }
    Ok(())
}
