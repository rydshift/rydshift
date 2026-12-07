//! Shared allocations across the boundary: an `Arc` or an `Rc` whose value crosses as bytes is
//! one allocation that the program and the island both hold, by a link either side names it by.
//! Each side keeps a copy of the value, and the island holds a phantom strong or weak reference
//! for each one the program holds, so the counts, `get_mut` and the drop are Rust's: the side
//! that lets go of the last strong reference drops the value, and the other lets go of its copy
//! without a destructor. A value changes only through its one strong reference, so a side that
//! holds a strong reference holds the value as it is, and a side that holds none takes the bytes
//! the other hands it over its copy.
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

use crate::__rydshift_extern_std::any::Any;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, convert::TryFrom, thread_local, vec::Vec};

use super::{Decode, Encode, Fault, Input, Malformed};

/// The links the program makes have this bit clear, and those the island makes have it set.
const ISLAND_LINK: u64 = 1 << 63;

/// A reference the program made or let go of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    RetainStrong,
    ReleaseStrong,
    RetainWeak,
    ReleaseWeak,
}

impl Decode for Change {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(Change::RetainStrong),
            1 => Ok(Change::ReleaseStrong),
            2 => Ok(Change::RetainWeak),
            3 => Ok(Change::ReleaseWeak),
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

    /// Holds one reference more or fewer for the program: true where it let go of the
    /// allocation's last strong reference, so the program drops its copy of the value.
    fn change(&mut self, change: Change) -> Result<bool, Malformed>;

    /// The allocation's strong and weak counts.
    fn counts(&self) -> (usize, usize);

    /// Makes a strong reference for the program of one of its weak ones: false where no strong
    /// reference is left. The program's copy is the value as it is, as no side changes a value
    /// a weak reference is left to.
    fn upgrade(&mut self) -> bool;
}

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
}

static LINKS: Mutex<Option<Links>> = Mutex::new(None);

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

fn is_showing() -> bool {
    SHOWING.with(|depth| depth.get() > 0)
}

/// The links, whole even where a holder panicked, as each change to them is made whole.
fn with_links<Answer>(body: impl FnOnce(&mut Links) -> Answer) -> Answer {
    let mut links = LINKS.lock().unwrap_or_else(PoisonError::into_inner);
    body(links.get_or_insert_with(Links::default))
}

fn wide(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

fn narrow(value: u64) -> Result<usize, Malformed> {
    usize::try_from(value).map_err(|_| Malformed::Shared)
}

mod pointers;

/// What the support's export `shared_hold` answers: the host wrote a link and a reference the
/// program made or let go of, and is told whether that let go of the allocation's last strong
/// reference.
pub fn answer_hold(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    let change = Change::decode(&mut input)?;
    input.finish()?;
    let last = with_links(|links| match links.entries.get_mut(&link) {
        Some(entry) => entry.0.change(change),
        // The program made the link and has not handed its reference over yet.
        None if link & ISLAND_LINK == 0 => {
            links.pending.entry(link).or_default().changed(change);
            Ok(false)
        }
        None => Err(Malformed::Shared),
    })?;
    Ok(last.encode(output)?)
}

/// What the support's export `shared_counts` answers: the strong and weak counts of the
/// allocation of the link the host wrote.
pub fn answer_counts(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    input.finish()?;
    let (strong, weak) = with_links(|links| {
        links
            .entries
            .get(&link)
            .map_or((0, 0), |entry| entry.0.counts())
    });
    wide(strong).encode(output)?;
    Ok(wide(weak).encode(output)?)
}

/// What the support's export `shared_upgrade` answers: whether a weak reference of the
/// program's to the allocation of the link the host wrote upgrades.
pub fn answer_upgrade(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let link = u64::decode(&mut input)?;
    input.finish()?;
    let upgraded = with_links(|links| {
        links
            .entries
            .get_mut(&link)
            .is_some_and(|entry| entry.0.upgrade())
    });
    Ok(upgraded.encode(output)?)
}
