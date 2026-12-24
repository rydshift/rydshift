//! A trait object in an allocation the program and the island share, an `Rc<dyn Trait>` or an
//! `Arc<dyn Trait>`: what the `Held` impl the driver writes for each such trait object calls
//! (`shared.rs`). The program's copy of an object it made is that object and the island's a proxy
//! of it, one type for each trait object: the program writes its objects as entries of its own,
//! whatever they are. The island writes a proxy as its entry, and an object of its own as an
//! island value the program holds a stand-in of, which the allocation keeps alive.
//!
//! Which allocations hold a proxy is kept by a weak reference to each, which keeps its address
//! from being given to another allocation while it is kept.

use crate::__rydshift_extern_core::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::island_values::{self, Table};
use super::proxy::{self, Proxy};
use super::{Decode, Encode, Input, Malformed, TooLong};

/// An object of the program's, which it holds by an entry of its own.
const PROGRAM_OBJECT: u8 = 0;
/// An object of the island's, which the program holds a stand-in of.
const ISLAND_OBJECT: u8 = 1;

/// What an allocation of the island's is known by while it is kept: whether its value lives.
trait Alive {
    fn alive(&self) -> bool;
}

/// The allocations whose value is a proxy, by the address of the value, each kept as `Kept`.
struct Marks<Kept: ?Sized + Alive> {
    marked: BTreeMap<usize, Box<Kept>>,
    /// How many were kept as the dead were last let go of.
    pruned: usize,
}

impl<Kept: ?Sized + Alive> Marks<Kept> {
    const fn new() -> Self {
        Marks {
            marked: BTreeMap::new(),
            pruned: 0,
        }
    }

    fn mark(&mut self, at: usize, kept: Box<Kept>) {
        self.marked.insert(at, kept);
        // The dead are let go of each time as many are kept again as were then.
        if self.marked.len() > self.pruned.saturating_mul(2) {
            self.marked.retain(|_, kept| kept.alive());
            self.pruned = self.marked.len();
        }
    }

    /// Whether the value at `at` is a proxy: it is, where the allocation kept at `at` lives,
    /// as no other allocation is at its address meanwhile.
    fn is_proxy(&mut self, at: usize) -> bool {
        match self.marked.get(&at) {
            Some(kept) if kept.alive() => true,
            Some(_) => {
                self.marked.remove(&at);
                false
            }
            None => false,
        }
    }
}

/// A pointer to the proxy of a trait object both sides share allocations of, which the program is
/// handed as the pointer to the object: the driver implements it for each such trait object.
pub trait Shared {
    type Object: super::Give;

    fn shared(self) -> Self::Object;
}

/// Where a value is, which names its allocation while it is held.
fn address<Value: ?Sized>(at: *const Value) -> usize {
    at.cast::<u8>().addr()
}

/// Reads an object the program writes, which is always one of its own: the proxy of it.
pub fn read<Made: Proxy>(input: &mut Input<'_>) -> Result<Made, Malformed> {
    match u8::decode(input)? {
        PROGRAM_OBJECT => Ok(Made::of(proxy::Held::owned(u64::decode(input)?))),
        other => Err(Malformed::Tag(other)),
    }
}

/// The entries the program holds stand-ins of each object of the island's by, by its address.
static SHOWN: Mutex<BTreeMap<usize, u64>> = Mutex::new(BTreeMap::new());

fn shown<Answer>(using: impl FnOnce(&mut BTreeMap<usize, u64>) -> Answer) -> Answer {
    let mut shown = SHOWN.lock().unwrap_or_else(PoisonError::into_inner);
    using(&mut shown)
}

/// Writes `value`, an object of the island's, as the island value the program holds a stand-in
/// of, which is one entry for as long as the program holds it.
fn write_island<Kind: Table, Value: ?Sized>(
    value: &Value,
    table: Kind,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    let at = address(value);
    let entry = shown(|shown| {
        if let Some(entry) = shown
            .get(&at)
            .copied()
            .filter(|entry| island_values::holds(*entry))
        {
            return entry;
        }
        // SAFETY: the value is in a shared allocation, whose last strong reference lets go of
        // the entry before it frees the value (`let_go`).
        let entry = unsafe { island_values::show(value, table) };
        shown.insert(at, entry);
        entry
    });
    ISLAND_OBJECT.encode(output)?;
    entry.encode(output)
}

/// Writes the object of the allocation whose value is `value`: a proxy as the program's entry, an
/// object of the island's as an island value of `table`.
pub fn write<Made: Proxy, Kind: Table, Value: ?Sized>(
    value: &Value,
    table: Kind,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    let at = address(value);
    if !with_rc_marks(|marks| marks.is_proxy(at)) && !with_arc_marks(|marks| marks.is_proxy(at)) {
        return write_island(value, table, output);
    }
    let proxy = crate::__rydshift_extern_core::ptr::from_ref(value).cast::<Made>();
    PROGRAM_OBJECT.encode(output)?;
    // SAFETY: the allocation at `at` was made of a `Made`, coerced to `Value`, and lives as long
    // as `value` does.
    unsafe { &*proxy }.entry().encode(output)
}

/// Lets go of the entry the program held the object at `at` by, which is being freed.
fn unshown(at: usize) {
    if let Some(entry) = shown(|shown| shown.remove(&at)) {
        island_values::release(entry);
    }
}

macro_rules! objects {
    ($module:ident, $pointer:ident, $kept:ty, $with:ident) => {
        pub mod $module {
            use crate::__rydshift_extern_core::mem::MaybeUninit;
            use crate::__rydshift_extern_std::boxed::Box;
            use crate::__rydshift_extern_std::$module::{Weak, $pointer as Pointer};

            use super::super::TooLong;
            use super::super::held::Parted;
            use super::super::proxy::Proxy;
            use super::{Alive, address, unshown, $with};

            impl<Value> Alive for Weak<Value> {
                fn alive(&self) -> bool {
                    self.strong_count() > 0
                }
            }

            /// The allocation of the proxy `read`, marked as one.
            pub fn made<Made: Proxy + Send + Sync + 'static>(read: Made) -> Pointer<Made> {
                let made = Pointer::new(read);
                let kept: Box<$kept> = Box::new(Pointer::downgrade(&made));
                $with(|marks| marks.mark(address(Pointer::as_ptr(&made)), kept));
                made
            }

            /// Lets go of a strong reference, with the program's object where it was the last:
            /// a proxy lets go of its entry without dropping the program's object, which the
            /// program drops, and an object of the island's is dropped here.
            pub fn let_go<Made: Proxy, Value: ?Sized>(
                held: Pointer<Value>,
                _parted: Parted<'_>,
            ) -> Result<bool, TooLong> {
                let at = address(Pointer::as_ptr(&held));
                if $with(|marks| marks.is_proxy(at)) {
                    let raw = Pointer::into_raw(held).cast::<Made>();
                    // SAFETY: the allocation was made of a `Made`, and coerced to `Value`.
                    let proxy = unsafe { Pointer::from_raw(raw) };
                    return Ok(match Pointer::into_inner(proxy) {
                        Some(last) => {
                            last.forget();
                            true
                        }
                        None => false,
                    });
                }
                let weak = Pointer::downgrade(&held);
                drop(held);
                let freed = weak.strong_count() == 0;
                if freed {
                    unshown(at);
                }
                Ok(freed)
            }

            /// A weak reference to an allocation of a proxy whose value was dropped.
            pub fn dead<Made>() -> Weak<Made> {
                let reserved = Pointer::<Made>::new_uninit();
                let dead: *const MaybeUninit<Made> = Pointer::downgrade(&reserved).into_raw();
                // SAFETY: a `MaybeUninit<Made>` is laid out as a `Made`, which a weak reference
                // reads nothing of once no strong one is left.
                unsafe { Weak::from_raw(dead.cast()) }
            }
        }
    };
}

std::thread_local! {
    static RC_MARKS: RefCell<Marks<dyn Alive>> = const { RefCell::new(Marks::new()) };
}

static ARC_MARKS: Mutex<Marks<dyn Alive + Send>> = Mutex::new(Marks::new());

fn with_rc_marks<Answer>(using: impl FnOnce(&mut Marks<dyn Alive>) -> Answer) -> Answer {
    RC_MARKS.with_borrow_mut(using)
}

fn with_arc_marks<Answer>(using: impl FnOnce(&mut Marks<dyn Alive + Send>) -> Answer) -> Answer {
    using(&mut ARC_MARKS.lock().unwrap_or_else(PoisonError::into_inner))
}

objects!(rc, Rc, dyn Alive, with_rc_marks);
objects!(sync, Arc, dyn Alive + Send, with_arc_marks);
