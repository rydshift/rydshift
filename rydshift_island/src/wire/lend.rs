//! How an export lends a function what it read for a parameter that borrows: each value a
//! reference refers to is read into a place the export holds for the call, and what holds the
//! references is made around them.

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::marker::PhantomData;
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::cells::{self, Reading, Walker};
use super::forget::Forget;
use super::located::{Found, Target};
use super::parts::{exact_vec, take_vector_layout};
use super::{Decode, Give, Input, Malformed, TooLong, lent_values};

mod adopting;
mod homes;
mod pools;
mod rows;
mod runs;
mod slices;
mod slots;
mod text;

use self::homes::Ending;
pub use self::homes::Homes;
use self::rows::Parting;
pub(super) use self::rows::{found as found_in_row, release as release_row};
use self::runs::Lodged;
use self::slices::{LentVec, Run};

/// What an export holds of what one parameter borrows. Each value it holds is a copy of the
/// program's, let go of without the program's destructors once the call is over.
#[derive(Default)]
pub struct Held {
    places: RefCell<Vec<Place>>,
    /// Whether what the call gives may refer to what is held.
    is_answered: bool,
    /// The numbers of the cells lent in those places, whose values go home with them.
    cells: RefCell<Vec<u64>>,
    /// What letting go of the places waits for, where the cells went home ahead of them.
    sent: RefCell<Option<cells::Sent>>,
}

/// One value an export holds, in a box of its own, of a type the holder does not name.
struct Place {
    at: *mut (),
    /// Lets go of the box at `at`.
    forget: unsafe fn(*mut ()),
    /// Visits the value in the box at `at`.
    walk: unsafe fn(*mut (), &mut Walker),
    /// Writes what the function left in the box at `at`, which it was lent to change, and lets
    /// go of the box.
    changed: Option<Changed>,
    /// Whether letting go of it sends it home.
    ending: Ending,
}

type Changed = unsafe fn(*mut (), &mut Vec<u8>) -> Result<(), TooLong>;

unsafe fn forget_place<Value: Forget>(at: *mut ()) {
    // SAFETY: `at` is a box of a `Value` that `hold` let go of, and is let go of once.
    unsafe { Box::from_raw(at.cast::<Value>()) }.forget();
}

unsafe fn walk_place<Value: Forget>(at: *mut (), walker: &mut Walker) {
    // SAFETY: `at` is a box of a `Value` the holder still holds, which nothing changes meanwhile.
    walker.visit(unsafe { &*at.cast::<Value>() });
}

unsafe fn give_place<Value: Give>(at: *mut (), output: &mut Vec<u8>) -> Result<(), TooLong> {
    // SAFETY: as for `forget_place`.
    unsafe { Box::from_raw(at.cast::<Value>()) }.give(output)
}

impl Held {
    pub fn new() -> Self {
        Held::default()
    }

    /// A holder of what the call may answer with a reference to.
    pub fn answered() -> Self {
        Held {
            places: RefCell::default(),
            is_answered: true,
            cells: RefCell::default(),
            sent: RefCell::default(),
        }
    }

    /// A holder that holds what it lends for the rest of the run.
    pub fn for_the_run() -> &'static Held {
        Box::leak(Box::new(Held::answered()))
    }

    /// What `read` reads of a value the host goes on holding, which this holder then holds.
    fn lending<'bytes, Value>(
        &self,
        input: &mut Input<'bytes>,
        read: impl FnOnce(&mut Input<'bytes>) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        if self.is_answered {
            input.answering(read)
        } else {
            input.lending(read)
        }
    }

    fn place<Value: Forget>(
        &self,
        value: Value,
        changed: Option<Changed>,
        ending: Ending,
    ) -> *mut Value {
        let at = Box::into_raw(Box::new(value));
        self.places.borrow_mut().push(Place {
            at: at.cast(),
            forget: forget_place::<Value>,
            walk: walk_place::<Value>,
            changed,
            ending,
        });
        at
    }

    /// Holds `value` until the holder is dropped.
    pub fn hold<'held, Value: Forget + 'held>(&'held self, value: Value) -> &'held Value {
        // SAFETY: the box lives until the holder drops, which the reference does not outlive,
        // and nothing else refers to it to change it.
        unsafe { &*self.place(value, None, Ending::Forgotten) }
    }

    /// Holds a value read since `reading` began as a copy of the program's, with the cells in it
    /// lent where they are; one whose cells are lent already is the value they are in.
    pub fn hold_shared<'held, Value: Forget + 'held>(
        &'held self,
        value: Value,
        reading: Reading,
    ) -> Result<&'held Value, Malformed> {
        let (numbers, lent) = reading.found::<Value>()?;
        if let Some(lent) = lent {
            cells::discard(value);
            // SAFETY: the value is held by the loan of its cells, which this one is within.
            return Ok(unsafe { &*lent });
        }
        let value = self.hold(value);
        if !numbers.is_empty() {
            self.cells.borrow_mut().extend_from_slice(&numbers);
            cells::place(value, numbers);
        }
        Ok(value)
    }

    /// Holds `value` for the function to change, and for what it leaves to be given back.
    pub fn hold_changed<'held, Value: Give + Forget + 'held>(
        &'held self,
        value: Value,
    ) -> Changing<'held, Value> {
        Changing::placed(self.place(value, Some(give_place::<Value>), homes::given::<Value>()))
    }

    /// Writes what the function left of each value it was lent to change, last read first,
    /// whether or not the function returned.
    pub fn give_back(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        // What borrows was read after what it borrows, so it is written while that is held.
        while let Some((at, changed)) = self.last_changed() {
            // SAFETY: the call is over, so nothing but what was already given refers to the box,
            // which is let go of here.
            unsafe { changed(at, output) }?;
        }
        Ok(())
    }

    /// Where `target` is in the values held to be changed: which of them, in the order they were
    /// read, and the path to it there.
    pub fn locate(&self, target: Target) -> Option<(u32, Found)> {
        let places = self.places.borrow();
        let changed = places.iter().filter(|place| place.changed.is_some());
        changed.zip(0_u32..).find_map(|(place, index)| {
            let mut walker = Walker::locating(target);
            // SAFETY: the box is held until the holder gives it back, which it has not yet.
            unsafe { (place.walk)(place.at, &mut walker) };
            walker.located().map(|found| (index, found))
        })
    }

    /// The value last read of those lent to change, which is no longer held.
    fn last_changed(&self) -> Option<(*mut (), Changed)> {
        let mut places = self.places.borrow_mut();
        let index = places.iter().rposition(|place| place.changed.is_some())?;
        let place = places.remove(index);
        place.changed.map(|changed| (place.at, changed))
    }
}

/// A value held to be changed, by the one reference made to it: a box the holder made, or a run
/// whose slots the holder keeps filled until the call is over.
pub struct Changing<'held, Value: ?Sized> {
    at: *mut Value,
    held: PhantomData<&'held mut Value>,
}

impl<'held, Value: ?Sized> Changing<'held, Value> {
    /// The value at `at`, which lives as long as the holder and is reached by nothing else.
    fn placed(at: *mut Value) -> Self {
        Changing {
            at,
            held: PhantomData,
        }
    }

    /// A value already lent to change, handed on as the one way to it.
    pub fn lent(value: &'held mut Value) -> Self {
        Changing::placed(ptr::from_mut(value))
    }

    pub fn into_mut(self) -> &'held mut Value {
        // SAFETY: what `at` points to lives as long as the holder, which the reference does not
        // outlive, and this is the only way to it until the holder gives it back.
        unsafe { &mut *self.at }
    }
}

/// A boxed slice lent shared, `Boxed`, which a reference to a `Box<[Element]>` the function takes
/// is.
pub struct LentBox<'held, Boxed: ?Sized>(pub &'held Boxed);

/// What an export hands a function: a value that may borrow, read with what it borrows, each
/// value a reference in it refers to held in `held`.
pub trait Lent<'held>: Sized {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed>;

    /// Reads where the island keeps the value `input` has next, which a reference to it borrows
    /// where it is: none of one that crosses as its value.
    fn referred(_input: &mut Input<'_>) -> Result<Option<*mut Self>, Malformed> {
        Ok(None)
    }

    /// A value behind a shared reference: a copy of the program's, which the program drops.
    fn lend_shared(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Self, Malformed>
    where
        Self: Forget + 'held,
    {
        let reading = Reading::begin();
        let value = held.lending(input, |input| Self::lend(input, held))?;
        held.hold_shared(value, reading)
    }

    /// A value behind a mutable reference: the function's for the call, and given back.
    fn lend_changed(input: &mut Input<'_>, held: &'held Held) -> Result<&'held mut Self, Malformed>
    where
        Self: Give + Forget + 'held,
    {
        let value = input.giving_up(|input| Self::lend(input, held))?;
        Ok(held.hold_changed(value).into_mut())
    }

    /// The elements of a slice behind a shared reference, as `lend_shared` lends one value.
    fn lend_elements(input: &mut Input<'_>, held: &'held Held) -> Result<&'held [Self], Malformed>
    where
        Self: Forget + 'held,
    {
        let reading = Reading::begin();
        // How many elements come before the first that has a cell in it.
        let mut plain = 0_usize;
        let before = held.kept();
        let Run {
            elements,
            placement,
            crossed,
            kept,
        } = held.lending(input, |input| {
            Run::read(input, held, || {
                if !reading.any() {
                    plain = plain.saturating_add(1);
                }
            })
        })?;
        let celled = reading.any();
        let placement = placement.map(|at| {
            if celled {
                (at, held.lends(before, crossed))
            } else {
                (at, held.lends_adopted(before, crossed, kept))
            }
        });
        held.hold_elements(elements, reading, plain, placement)
    }

    /// The elements of a slice behind a mutable reference, as `lend_changed` lends one value.
    fn lend_elements_changed(
        input: &mut Input<'_>,
        held: &'held Held,
    ) -> Result<Changing<'held, [Self]>, Malformed>
    where
        Self: Give + Forget + 'held,
    {
        let before = held.kept();
        let Run {
            elements,
            placement,
            crossed,
            ..
        } = input.giving_up(|input| Run::read(input, held, || {}))?;
        let length = elements.len();
        let filled = match placement {
            // Nothing else is lent of what is lent to change, so no slot of it is another's.
            Some(at) => rows::fill(
                at,
                elements,
                length,
                &held.lends_changing(before, crossed),
                Parting::EACH,
            )?,
            None => Err(elements),
        };
        match filled {
            Ok(run) => {
                let at = run.at;
                held.hold_changed(run);
                // Each slot of the run holds an element until the holder gives it back, which it
                // does once the call is over, and nothing else is lent of it.
                Ok(Changing::placed(ptr::slice_from_raw_parts_mut(at, length)))
            }
            Err(elements) => Ok(Changing::lent(
                held.hold_changed(LentVec(elements))
                    .into_mut()
                    .0
                    .as_mut_slice(),
            )),
        }
    }

    /// A vector of these behind a shared reference, as `lend_shared` lends one value.
    fn lend_vec(input: &mut Input<'_>, held: &'held Held) -> Result<&'held Vec<Self>, Malformed>
    where
        Vec<Self>: Forget + 'held,
    {
        let reading = Reading::begin();
        let before = held.kept();
        let (run, capacity) = held.lending(input, |input| {
            let run = Run::read(input, held, || {})?;
            let capacity = take_vector_layout::<Self>(input, run.elements.len())?;
            Ok((run, capacity))
        })?;
        let Run {
            elements,
            placement,
            crossed,
            kept,
        } = run;
        // A vector with a cell in it is the one value its cells are found in.
        let Some(at) = placement.filter(|_| !reading.any()) else {
            return held.hold_shared(exact_vec(elements, capacity)?, reading);
        };
        // No cell is in it, which is what its elements are visited for.
        let parting = Parting {
            forget: Forget::forget,
            walk: |_, _| {},
        };
        let length = elements.len();
        match rows::fill(
            at,
            elements,
            capacity,
            &held.lends_adopted(before, crossed, kept),
            parting,
        )? {
            Ok(run) => {
                let at = held.hold(run).at;
                // SAFETY: the row has room for `capacity` elements from `at`, whose first `length`
                // the holder borrows. That the vector's own allocation holds them is asked for by
                // what frees or grows it, and nothing does: a shared reference to it is all that
                // is lent, and it is never dropped.
                let vector = unsafe { Vec::from_raw_parts(at, length, capacity) };
                Ok(&held.hold(Lodged::of(vector)).0)
            }
            Err(elements) => held.hold_shared(exact_vec(elements, capacity)?, reading),
        }
    }

    /// A boxed slice of these behind a shared reference, as `lend_shared` lends one value.
    fn lend_box(
        input: &mut Input<'_>,
        held: &'held Held,
    ) -> Result<LentBox<'held, Box<[Self]>>, Malformed>
    where
        Box<[Self]>: Forget + 'held,
    {
        let reading = Reading::begin();
        let before = held.kept();
        let Run {
            elements,
            placement,
            crossed,
            kept,
        } = held.lending(input, |input| Run::read(input, held, || {}))?;
        let Some(at) = placement.filter(|_| !reading.any()) else {
            return held
                .hold_shared(elements.into_boxed_slice(), reading)
                .map(LentBox);
        };
        let parting = Parting {
            forget: |elements| elements.into_boxed_slice().forget(),
            walk: |_, _| {},
        };
        let length = elements.len();
        let lending = held.lends_adopted(before, crossed, kept);
        match rows::fill(at, elements, length, &lending, parting)? {
            Ok(run) => {
                let elements = ptr::slice_from_raw_parts_mut(held.hold(run).at, length);
                // SAFETY: as for `lend_vec`: the box is lent shared, and never dropped.
                let boxed = unsafe { Box::from_raw(elements) };
                Ok(LentBox(&held.hold(Lodged::of(boxed)).0))
            }
            Err(elements) => held
                .hold_shared(elements.into_boxed_slice(), reading)
                .map(LentBox),
        }
    }
}

impl<'held, Value: Lent<'held> + Forget> Lent<'held> for &'held Value {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        let read_at = lent_values::read_at(input);
        Value::lend_shared(input, held).inspect(|lent| lent_values::lent(read_at, *lent))
    }
}

impl<'held, Value: Lent<'held> + Give + Forget> Lent<'held> for &'held mut Value {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        // One a cell holds is the place it refers to, kept for as long as the cell holds it.
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            // One the island keeps changes where it is, which the program's place goes on naming.
            if let Some(kept) = Value::referred(input)? {
                // SAFETY: `referred` reads where the island keeps a value the host holds, which
                // the cell lends only through this reference.
                return unsafe { cells::referred::kept_place(number, waits, kept) };
            }
            if waits {
                return Value::lend(input, held)
                    .map(|value| held.hold_home(number, value).into_mut());
            }
            return cells::referred::read_numbered(
                number,
                waits,
                input,
                |input| Value::lend(input, held),
                None,
            );
        }
        let read_at = lent_values::read_at(input);
        Value::lend_changed(input, held).inspect(|lent| lent_values::lent(read_at, &**lent))
    }
}

/// A marker holds no value, so it is lent as itself and nothing of it is read.
impl<'held, Marked: ?Sized> Lent<'held> for PhantomData<Marked> {
    fn lend(_input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
        Ok(PhantomData)
    }
}

/// What borrows nothing is lent as the value read of it.
macro_rules! lent_as_read {
    ($($value:ty),* $(,)?) => {$(
        impl<'held> Lent<'held> for $value {
            fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
                <$value as Decode>::decode(input)
            }
        }
    )*};
}

lent_as_read!(
    (),
    std::io::Error,
    std::io::ErrorKind,
    std::fmt::Error,
    std::string::FromUtf8Error,
    std::ops::RangeFull,
    std::cmp::Ordering,
    std::process::ExitCode,
    !,
    std::time::Duration,
    std::net::IpAddr,
    std::net::Ipv4Addr,
    std::net::Ipv6Addr,
    std::net::SocketAddr,
    std::net::SocketAddrV4,
    std::net::SocketAddrV6,
);

#[cfg(rydshift_tables)]
lent_as_read!(std::hash::RandomState);

#[cfg(any(unix, target_os = "wasi"))]
lent_as_read!(std::ffi::OsString, std::path::PathBuf);
