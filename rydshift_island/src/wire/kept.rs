//! What an export keeps for its call or for the values it gives. What a generic export's proxies'
//! answers borrow is kept for the call: the program's answer lives in the program, so a reference
//! in it is read into a value the island keeps, and lent from there for as long as the reference
//! may live, which is within the export's call. What a value the island keeps borrows of the
//! export's arguments is kept by every value the call gives, until the last of them is dropped,
//! on whichever thread that is: an `Arc` the call gives may be let go of on another.

use crate::__rydshift_extern_std::any::Any;
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Arc, Mutex, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::cells;
use super::lend::Held;

/// What one export's call keeps.
#[derive(Default)]
struct Kept {
    /// Freed as the call ends.
    call: Vec<*mut dyn Any>,
    /// Kept by each value the call gives, and by the call itself until it ends.
    shared: Keeps,
    /// Where each value the host holds is that may store what the call keeps, and keeps that too
    /// once the call ends.
    storing: Vec<usize>,
    /// The frame, further out, that keeps what this call keeps, where one does.
    into: Option<usize>,
}

/// The frame that keeps what the innermost call keeps.
fn keeping(frames: &mut [Kept]) -> Option<&mut Kept> {
    match frames.last()?.into {
        Some(depth) => frames.get_mut(depth),
        None => frames.last_mut(),
    }
}

/// The frame that keeps what the innermost call keeps, to read.
fn keeping_ref(frames: &[Kept]) -> Option<&Kept> {
    match frames.last()?.into {
        Some(depth) => frames.get(depth),
        None => frames.last(),
    }
}

/// Where what the innermost call keeps is kept: the depth of its frame among the thread's, or
/// none where no call entered one.
pub fn depth() -> Option<usize> {
    FRAMES.with_borrow(|frames| {
        let last = frames.len().checked_sub(1)?;
        Some(frames.get(last)?.into.unwrap_or(last))
    })
}

/// A value kept by the values that may borrow it, of a type the keeper does not name.
struct Shared {
    at: *mut (),
    /// Drops the box at `at`, which holds a value of the type it was made for.
    free: unsafe fn(*mut ()),
}

// SAFETY: a value the call kept reaches another thread only in what an `Arc` the call gives
// keeps, which the driver lets cross only where each value it may borrow is `Send` and `Sync`
// (`shared.rs` of the driver's crossing), so it may be read and dropped there.
unsafe impl Send for Shared {}
// SAFETY: as for `Send`: nothing reads the value through a `Shared`, which only frees it.
unsafe impl Sync for Shared {}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: `free` is the one `keep_shared` paired with the box, which drops once here.
        unsafe { (self.free)(self.at) };
    }
}

unsafe fn free_shared<Value>(at: *mut ()) {
    // SAFETY: `at` is a box of a `Value` that `keep_shared` let go of.
    drop(unsafe { Box::from_raw(at.cast::<Value>()) });
}

std::thread_local! {
    /// What each export on the thread that entered a frame keeps, innermost last.
    static FRAMES: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

/// What each value the host holds by its address keeps, where it keeps anything: a value given
/// on one thread may be let go of on another.
static HANDLED: Mutex<BTreeMap<usize, Keeps>> = Mutex::new(BTreeMap::new());
/// What each value or slice of them the host was shown keeps, where it keeps anything, as last
/// shown: kept, at most, until another is shown at the same address.
static SHOWN: Mutex<BTreeMap<usize, Keeps>> = Mutex::new(BTreeMap::new());

/// `body` of `table`, whole even where a holder panicked, as each change to it is made whole.
fn with_table<Answer>(
    table: &Mutex<BTreeMap<usize, Keeps>>,
    body: impl FnOnce(&mut BTreeMap<usize, Keeps>) -> Answer,
) -> Answer {
    body(&mut table.lock().unwrap_or_else(PoisonError::into_inner))
}

/// The frame of an export's call, which drops what it kept as the call ends.
pub struct Frame(());

impl Frame {
    /// Enters a frame for the export's call.
    pub fn enter() -> Frame {
        FRAMES.with_borrow_mut(|frames| frames.push(Kept::default()));
        Frame(())
    }

    /// Enters a frame for the export's call that keeps what it keeps in the frame at `depth`, a
    /// call further out whose values what this call keeps may live as long as.
    pub fn kept_in(depth: usize) -> Frame {
        FRAMES.with_borrow_mut(|frames| {
            let into = (depth < frames.len()).then_some(depth);
            frames.push(Kept {
                into,
                ..Kept::default()
            });
        });
        Frame(())
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        let storing = FRAMES.with_borrow_mut(|frames| {
            frames
                .last_mut()
                .map(|frame| std::mem::take(&mut frame.storing))
        });
        for address in storing.unwrap_or_default() {
            handed(address);
        }
        // Taken out first, so a destructor that keeps something finds the frames free.
        let kept = FRAMES.with_borrow_mut(Vec::pop).unwrap_or_default();
        for value in kept.call {
            // SAFETY: each pointer is a box `keep` let go of into this frame, freed once here.
            drop(unsafe { Box::from_raw(value) });
        }
    }
}

/// Keeps `value` until the call of the innermost export that entered a frame ends, or that of
/// the call further out it keeps what it keeps in, or for the rest of the run where none did.
///
/// # Safety
///
/// The reference given is used only while that call runs.
pub unsafe fn keep<'kept, Value: Any>(value: Value) -> &'kept Value {
    let kept = Box::into_raw(Box::new(value));
    let erased: *mut dyn Any = kept;
    FRAMES.with_borrow_mut(|frames| {
        if let Some(frame) = keeping(frames) {
            frame.call.push(erased);
        }
    });
    // SAFETY: the box is freed only as the frame it went into is dropped, at the end of the
    // call the caller uses the reference within, or never where no frame was entered.
    unsafe { &*kept }
}

/// Keeps `value` until the call of the innermost export that entered a frame ends and every
/// value it gave is dropped, or for the rest of the run where none entered one.
///
/// # Safety
///
/// The reference given is used only within that call, or by a value the call gives.
pub unsafe fn keep_shared<'kept, Value>(value: Value) -> &'kept Value {
    // SAFETY: the value lives while the frame or a value given in it holds it, as the caller
    // uses the reference.
    unsafe { &*kept_at(value) }
}

/// Keeps `value` as `keep_shared` does, lent to change.
///
/// # Safety
///
/// As for `keep_shared`, and the reference given is the only one to the value.
pub unsafe fn keep_mut<'kept, Value>(value: Value) -> &'kept mut Value {
    // SAFETY: as in `keep_shared`, and nothing else refers to the box.
    unsafe { &mut *kept_at(value) }
}

/// A holder of what an export was lent to change, kept by the values its call gives, and the
/// number the program named it by.
struct GoingHome {
    number: u64,
    held: Held,
}

/// Keeps `held` as `keep_shared` does, and sends what it holds home among the news of the cells
/// as cell `number` once it is freed: no value that borrows it is left then.
///
/// # Safety
///
/// As for `keep_shared`.
pub unsafe fn keep_going_home<'kept>(number: u64, held: Held) -> &'kept Held {
    let at = kept_with(GoingHome { number, held }, send_home);
    // SAFETY: as in `keep_shared`.
    unsafe { &(*at).held }
}

unsafe fn send_home(at: *mut ()) {
    // SAFETY: `at` is a box of a `GoingHome` that `keep_going_home` let go of.
    let going = unsafe { Box::from_raw(at.cast::<GoingHome>()) };
    cells::went_home(going.number, |output| going.held.give_back(output));
}

/// Where `value` is kept, as `keep_shared` keeps it.
fn kept_at<Value>(value: Value) -> *mut Value {
    kept_with(value, free_shared::<Value>)
}

/// Where `value` is kept, as `keep_shared` keeps it, freed by `free`.
fn kept_with<Value>(value: Value, free: unsafe fn(*mut ())) -> *mut Value {
    let at = Box::into_raw(Box::new(value));
    let kept = Arc::new(Shared {
        at: at.cast::<()>(),
        free,
    });
    FRAMES.with_borrow_mut(|frames| match keeping(frames) {
        Some(frame) => frame.shared.add(kept),
        // Nothing would free it before every borrow of it ends.
        None => std::mem::forget(kept),
    });
    at
}

/// What a value the island gives keeps of what its call's arguments were read into, each by where
/// its count is, so that what two values both keep is kept once.
#[derive(Clone, Default)]
pub struct Keeps(BTreeMap<usize, Arc<Shared>>);

impl Keeps {
    fn add(&mut self, kept: Arc<Shared>) {
        self.0.insert(Arc::as_ptr(&kept).expose_provenance(), kept);
    }

    /// Keeps what `other` keeps too.
    pub fn merge(&mut self, other: Keeps) {
        self.0.extend(other.0);
    }

    /// What a value given now keeps: what the innermost call shares, which the value may
    /// borrow.
    pub fn now() -> Keeps {
        FRAMES.with_borrow(|frames| {
            keeping_ref(frames)
                .map(|frame| frame.shared.clone())
                .unwrap_or_default()
        })
    }

    /// Hands what a value given back or lent keeps to the innermost call, which goes on using
    /// the value and may give it, or what borrows the same, again; where no call entered a
    /// frame, nothing frees it.
    pub fn adopt(self) {
        if self.0.is_empty() {
            return;
        }
        FRAMES.with_borrow_mut(|frames| match keeping(frames) {
            Some(frame) => frame.shared.0.extend(self.0),
            None => std::mem::forget(self.0),
        });
    }
}

/// Records what the value the host holds at `address` keeps.
pub fn handed(address: usize) {
    let keeps = Keeps::now();
    if !keeps.0.is_empty() {
        with_table(&HANDLED, |handled| handled.insert(address, keeps));
    }
}

/// Has the value the host holds at `address`, which is lent to the innermost call, keep what the
/// call keeps once it ends, as the value may have stored a borrow of any of it.
pub fn storing(address: usize) {
    FRAMES.with_borrow_mut(|frames| {
        if let Some(frame) = frames.last_mut() {
            frame.storing.push(address);
        }
    });
}

/// What the value at `address`, which the host gave back or let go of, kept.
pub fn handed_back(address: usize) -> Keeps {
    with_table(&HANDLED, |handled| handled.remove(&address)).unwrap_or_default()
}

/// Records what a value or the elements at `address`, which the host is shown, keep: what the
/// call that shows them borrowed of what keeps anything.
pub fn shown(address: usize) {
    let keeps = Keeps::now();
    if !keeps.0.is_empty() {
        with_table(&SHOWN, |shown| shown.insert(address, keeps));
    }
}

/// Hands what the value or the elements at `address`, which the host lends, keep to the
/// innermost call too, for what the call gives that borrows the same.
pub fn lent(address: usize) {
    let keeps = with_table(&HANDLED, |handled| handled.get(&address).cloned())
        .or_else(|| with_table(&SHOWN, |shown| shown.get(&address).cloned()));
    if let Some(keeps) = keeps {
        keeps.adopt();
    }
}
