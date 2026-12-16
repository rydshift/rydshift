//! The values of the island's that the program holds as island values
//! (`docs/whitepaper/generic-islands.md`): each by its entry in a table of the thread, which
//! holds the value's address behind the table of the functions of its type that the island
//! functions of the island value's methods call. A value lent is taken out of the table as the
//! call it was lent to returns; one given is kept until the program drops it or gives it back.
//! A type is an entry too, which a method of no value is called by: the island binds the types
//! of the island values it hands the program for the call it hands them to.

use crate::__rydshift_extern_std::any::type_name;
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::Malformed;
use super::kept::{self, Keeps};

/// Whether the bounds of an island value's type ask for `Copy`, which the program's copies of one
/// are all of one entry by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Copies {
    /// It is moved: the program holds it in one place at a time.
    None,
    /// The program holds its copies until the call they were handed in returns.
    ForCall,
    /// The program may hold a copy for the rest of the run.
    ForRun,
}

/// The table of the functions of a type, one for each method of an island value's impls.
pub trait Table: Copy {
    const COPIES: Copies = Copies::None;

    /// Whether `other` calls the same function for every method, which makes the two one type
    /// to every call through them.
    fn same(&self, other: &Self) -> bool;

    /// Keeps what the table holds of the call that made it for as long as a value the program
    /// owns is held by it: the entries of the slots' implementations its family names.
    fn retain(&self) {}

    /// Lets go of what `retain` kept, as the value leaves the table.
    fn let_go(&self) {}
}

/// What the table holds at an entry's address: the type's table, then where the value is.
#[repr(C)]
struct Registered<Kind, Value: ?Sized> {
    table: Kind,
    value: *mut Value,
}

/// How the table holds a value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// The table owns it, and drops it unless it is given back.
    Owned,
    /// The table owns it, and the program any number of copies of it.
    Copied,
    /// It is lent for a call, which it outlives.
    Lent,
    /// It is lent to change for a call, which it outlives, and nothing else reaches it.
    LentMut,
    /// The entry is a type's, of no value.
    Type,
}

/// Makes a copy of the value an address points to, and gives the copy's address.
type CopyOf = unsafe fn(*mut ()) -> *mut ();

struct Entry {
    at: *mut (),
    /// Frees what `at` points to, and drops the value where the table owns it.
    free: unsafe fn(*mut ()),
    /// Lets go of what the table of a value the table owns kept, read at `at`.
    let_go: unsafe fn(*mut ()),
    /// The name of the value's type, which a value read back is checked against.
    value: &'static str,
    held: Held,
    /// What a value given may borrow of its call's arguments, dropped after the value.
    keeps: Keeps,
    /// Makes a copy of what `at` points to, where the program copies the value.
    copy: Option<CopyOf>,
}

#[derive(Default)]
struct Values {
    next: u64,
    entries: BTreeMap<u64, Entry>,
    /// The entry of each type: the name of its table's type, the name of the type, the entry.
    types: Vec<(&'static str, &'static str, u64)>,
    /// The entries of values the program copies, which go with the call each was handed in.
    copied: Vec<u64>,
}

std::thread_local! {
    static VALUES: RefCell<Values> = RefCell::new(Values::default());
    /// The types of the island values the island has handed the program in the calls it is
    /// in, each by the name of its island value, with where the call that handed them keeps
    /// what it keeps, innermost last.
    static TYPES: RefCell<Vec<(&'static str, u64, Option<usize>)>> = const { RefCell::new(Vec::new()) };
}

unsafe fn let_go_of<Kind: Table>(at: *mut ()) {
    // SAFETY: every entry begins with the table of its type, which `at` points to.
    unsafe { (*at.cast::<Kind>()).let_go() };
}

fn kept_nothing(_: *mut ()) {}

unsafe fn free_lent<Kind, Value: ?Sized>(at: *mut ()) {
    // SAFETY: `at` is a box of `Registered<Kind, Value>` its entry let go of, freed once here.
    drop(unsafe { Box::from_raw(at.cast::<Registered<Kind, Value>>()) });
}

unsafe fn free_owned<Kind, Value>(at: *mut ()) {
    // SAFETY: as for `free_lent`, and the value is a box the table owns, dropped once here.
    let registered = unsafe { Box::from_raw(at.cast::<Registered<Kind, Value>>()) };
    // SAFETY: `value` is the box the entry was made with, which nothing else frees.
    drop(unsafe { Box::from_raw(registered.value) });
}

/// A copy of what `at` points to, with a box of its own for the value.
unsafe fn copy_of<Kind: Table, Value>(at: *mut ()) -> *mut () {
    // SAFETY: `at` is of `Registered<Kind, Value>`, whose value is in the box the entry was made
    // with and of a `Copy` type.
    let (table, value) = unsafe {
        let registered = &*at.cast::<Registered<Kind, Value>>();
        (registered.table, registered.value.read())
    };
    Box::into_raw(Box::new(Registered {
        table,
        value: Box::into_raw(Box::new(value)),
    }))
    .cast::<()>()
}

fn enter<Kind: Table, Value: ?Sized>(
    table: Kind,
    value: *mut Value,
    held: Held,
    free: unsafe fn(*mut ()),
    copy: Option<CopyOf>,
) -> u64 {
    let (keeps, let_go): (Keeps, unsafe fn(*mut ())) = match held {
        Held::Owned | Held::Copied => {
            table.retain();
            (Keeps::now(), let_go_of::<Kind>)
        }
        Held::Lent | Held::LentMut | Held::Type => (Keeps::default(), kept_nothing),
    };
    let at = Box::into_raw(Box::new(Registered { table, value })).cast::<()>();
    VALUES.with_borrow_mut(|values| {
        values.next = values.next.wrapping_add(1);
        let entry = values.next;
        values.entries.insert(
            entry,
            Entry {
                at,
                free,
                value: type_name::<Value>(),
                held,
                keeps,
                let_go,
                copy,
            },
        );
        if held == Held::Copied && Kind::COPIES == Copies::ForCall {
            values.copied.push(entry);
        }
        entry
    })
}

/// A new entry of a copy of the value at `entry`, which the program changes apart from the others.
pub fn renew(entry: u64) -> u64 {
    VALUES.with_borrow_mut(|values| {
        let Some((held, copy)) = values
            .entries
            .get(&entry)
            .and_then(|held| held.copy.map(|copy| (held, copy)))
        else {
            // The program then names an entry of no value it copies, which its use reports.
            return entry;
        };
        let renewed = Entry {
            // SAFETY: `copy` is the one made for what `at` points to.
            at: unsafe { copy(held.at) },
            free: held.free,
            // The copy keeps what the first one does, which lets go of it.
            let_go: kept_nothing,
            value: held.value,
            held: Held::Copied,
            keeps: held.keeps.clone(),
            copy: Some(copy),
        };
        values.next = values.next.wrapping_add(1);
        let made = values.next;
        values.entries.insert(made, renewed);
        if values.copied.contains(&entry) {
            values.copied.push(made);
        }
        made
    })
}

/// Takes the entry out of the table, which frees what it held.
fn remove(entry: u64) {
    if let Some(removed) = VALUES.with_borrow_mut(|values| values.entries.remove(&entry)) {
        // SAFETY: `let_go` reads the table `at` begins with, and `free` is the one that matches
        // how `at` was made, and runs once.
        unsafe { (removed.let_go)(removed.at) };
        // SAFETY: as above: `free` matches how `at` was made, and the entry is gone, so it runs
        // once.
        unsafe { (removed.free)(removed.at) };
    }
}

/// An entry lent for a call, taken out of the table as the call returns.
pub struct LentEntry(u64);

impl LentEntry {
    pub fn entry(&self) -> u64 {
        self.0
    }
}

impl Drop for LentEntry {
    fn drop(&mut self) {
        remove(self.0);
    }
}

/// Lends `value` to the program for the call the entry is dropped at the end of.
pub fn lend<Kind: Table, Value: ?Sized>(value: &Value, table: Kind) -> LentEntry {
    // The address is read only while the entry is in the table, which it leaves before the
    // borrow ends, and never written through.
    let address = std::ptr::from_ref(value).cast_mut();
    LentEntry(enter(
        table,
        address,
        Held::Lent,
        free_lent::<Kind, Value>,
        None,
    ))
}

/// Lends `value`, a trait object, to the program to change for the call the entry is dropped at the
/// end of: the program puts no other value in its place, as it knows no size of it.
pub fn lend_mut<Kind: Table, Value: ?Sized>(value: &mut Value, table: Kind) -> LentEntry {
    LentEntry(enter(
        table,
        value,
        Held::LentMut,
        free_lent::<Kind, Value>,
        None,
    ))
}

/// Shows the program `value`, a shared allocation's, which it holds until it lets go of the entry.
///
/// # Safety
///
/// The value lives at least until the entry is released: `objects.rs` releases it before the
/// allocation frees it.
pub unsafe fn show<Kind: Table, Value: ?Sized>(value: &Value, table: Kind) -> u64 {
    let address = std::ptr::from_ref(value).cast_mut();
    enter(table, address, Held::Shown, free_lent::<Kind, Value>, (None, None))
}

/// Whether the table still holds `entry`.
pub fn holds(entry: u64) -> bool {
    VALUES.with_borrow(|values| values.entries.contains_key(&entry))
}

/// Gives `value` to the program, which holds it until it drops it or gives it back.
pub fn give<Kind: Table, Value>(value: Value, table: Kind) -> u64 {
    let address = Box::into_raw(Box::new(value));
    let (held, copy): (Held, Option<CopyOf>) = match Kind::COPIES {
        Copies::None => (Held::Owned, None),
        Copies::ForCall | Copies::ForRun => (Held::Copied, Some(copy_of::<Kind, Value>)),
    };
    let housing = Some(Housing::of::<Kind, Value>());
    enter(table, address, held, free_owned::<Kind, Value>, (copy, housing))
}

/// The address of what the table holds at `entry`, where it holds a value of type `Value` held
/// as `allowed` says.
fn found<Value: ?Sized>(entry: u64, allowed: &[Held]) -> Result<*mut (), Malformed> {
    VALUES.with_borrow(|values| {
        values
            .entries
            .get(&entry)
            .filter(|found| found.value == type_name::<Value>() && allowed.contains(&found.held))
            .map(|found| found.at)
            .ok_or(Malformed::IslandValue)
    })
}

/// The value given back at `entry`, which the program no longer holds.
pub fn take<Kind: Table, Value>(entry: u64) -> Result<Value, Malformed> {
    if Kind::COPIES != Copies::None {
        let at = found::<Value>(entry, &[Held::Copied])?;
        lent_keeps(entry);
        // SAFETY: the name says the entry holds the address of a `Value`, of a `Copy` type.
        return Ok(unsafe { (*at.cast::<Registered<Kind, Value>>()).value.read() });
    }
    found::<Value>(entry, &[Held::Owned])?;
    let removed = VALUES
        .with_borrow_mut(|values| values.entries.remove(&entry))
        .ok_or(Malformed::IslandValue)?;
    // The call goes on with the value, which may still borrow what it kept.
    removed.keeps.adopt();
    // SAFETY: as in `remove`.
    unsafe { (removed.let_go)(removed.at) };
    // SAFETY: the entry held a value of `Value` the table owns behind its table, which is read
    // out once, its boxes freed without dropping it again.
    let registered = unsafe { Box::from_raw(removed.at.cast::<Registered<Kind, Value>>()) };
    // SAFETY: `value` is the box the entry was made with, moved out once here.
    Ok(*unsafe { Box::from_raw(registered.value) })
}

/// The table of the value or the type at `entry`.
pub fn table<Kind: Table>(entry: u64) -> Result<Kind, Malformed> {
    let at = VALUES
        .with_borrow(|values| values.entries.get(&entry).map(|found| found.at))
        .ok_or(Malformed::IslandValue)?;
    // SAFETY: every entry begins with the table of its type, of the island value whose island
    // function asks for it, which the program calls with that value's entry alone.
    Ok(unsafe { *at.cast::<Kind>() })
}

/// The value at `entry`, however the table holds it.
///
/// # Safety
///
/// `Kind` is the table of the entry's type, and the reference is used only while the entry is
/// in the table.
pub unsafe fn value<'value, Kind, Value: ?Sized>(entry: u64) -> Result<&'value Value, Malformed> {
    let at = found::<Value>(
        entry,
        &[Held::Owned, Held::Copied, Held::Lent, Held::LentMut],
    )?;
    lent_keeps(entry);
    // SAFETY: the name says the entry holds the address of a `Value`, which lives while the
    // entry is in the table.
    Ok(unsafe { &*(*at.cast::<Registered<Kind, Value>>()).value })
}

/// The value at `entry` to change, where the table owns it or it is lent to change.
///
/// # Safety
///
/// As for `value`, and nothing else reaches the value while the reference is used.
pub unsafe fn value_mut<'value, Kind, Value: ?Sized>(
    entry: u64,
) -> Result<&'value mut Value, Malformed> {
    let at = found::<Value>(entry, &[Held::Owned, Held::Copied, Held::LentMut])?;
    lent_keeps(entry);
    // SAFETY: as for `value`.
    Ok(unsafe { &mut *(*at.cast::<Registered<Kind, Value>>()).value })
}

/// Hands what the value at `entry` keeps to the call it is lent to, for what the call gives
/// that borrows the same.
fn lent_keeps(entry: u64) {
    let keeps = VALUES.with_borrow(|values| {
        values
            .entries
            .get(&entry)
            .map(|found| found.keeps.clone())
            .unwrap_or_default()
    });
    keeps.adopt();
}

/// Drops what the table holds at `entry`, which the program let go of.
pub fn release(entry: u64) {
    remove(entry);
}

/// The entry of the type `table` is the table of, which is the same for every value of it.
pub fn type_entry<Kind: Table, Value: ?Sized>(table: Kind) -> u64 {
    let name = type_name::<Value>();
    let kind = type_name::<Kind>();
    let known = VALUES.with_borrow(|values| {
        values
            .types
            .iter()
            .filter(|(known, known_name, _)| *known == kind && *known_name == name)
            .map(|(_, _, entry)| *entry)
            .find(|entry| self::table::<Kind>(*entry).is_ok_and(|known| known.same(&table)))
    });
    if let Some(entry) = known {
        return entry;
    }
    let entry = enter(
        table,
        std::ptr::null_mut::<()>(),
        Held::Type,
        free_lent::<Kind, ()>,
        None,
    );
    VALUES.with_borrow_mut(|values| values.types.push((kind, name, entry)));
    entry
}

/// The types `types` binds, until it is dropped, with how many entries of copied values there were
/// as the call began.
pub struct Bound {
    types: usize,
    copied: usize,
}

impl Drop for Bound {
    fn drop(&mut self) {
        TYPES.with_borrow_mut(|types| types.truncate(self.types));
        let over = VALUES.with_borrow_mut(|values| {
            values
                .copied
                .split_off(self.copied.min(values.copied.len()))
        });
        for entry in over {
            remove(entry);
        }
    }
}

/// Binds each type of `types` to the name of its island value, for the call the binding is
/// dropped at the end of.
pub fn bind(bound: &[(&'static str, u64)]) -> Bound {
    let depth = kept::depth();
    let copied = VALUES.with_borrow(|values| values.copied.len());
    TYPES.with_borrow_mut(|types| {
        let start = types.len();
        types.extend(bound.iter().map(|(name, entry)| (*name, *entry, depth)));
        Bound {
            types: start,
            copied,
        }
    })
}

/// The type the island value called `name` stands for in the innermost call that bound one.
pub fn current(name: &str) -> Result<u64, Malformed> {
    TYPES.with_borrow(|types| {
        types
            .iter()
            .rev()
            .find(|(bound, ..)| *bound == name)
            .map(|(_, entry, _)| *entry)
            .ok_or(Malformed::IslandValue)
    })
}

/// Enters the frame of the call of a method of the island value called `name`, whose family
/// borrows for lifetimes of the call that handed the program its values: what the method keeps
/// of what it is handed may live as long as those lifetimes, so the frame of that call keeps it.
pub fn within(name: &str) -> kept::Frame {
    let depth = TYPES.with_borrow(|types| {
        types
            .iter()
            .rev()
            .find(|(bound, ..)| *bound == name)
            .and_then(|(_, _, depth)| *depth)
    });
    match depth {
        Some(depth) => kept::Frame::kept_in(depth),
        None => kept::Frame::enter(),
    }
}
