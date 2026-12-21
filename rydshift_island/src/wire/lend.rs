//! How an export lends a function what it read for a parameter that borrows: each value a
//! reference refers to is read into a place the export holds for the call, and what holds the
//! references is made around them.

use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::marker::PhantomData;
use crate::__rydshift_extern_std::{borrow::ToOwned, boxed::Box, slice, string::String, vec::Vec};

use super::allocations::Lasting;
use super::cells::{self, Reading, Walker};
use super::forget::Forget;
use super::located::Target;
use super::parts::take_elements;
use super::{Decode, Give, Input, Malformed, TooLong, encode_length};

mod homes;

pub use self::homes::Homes;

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
    fn lending<Value>(
        &self,
        input: &mut Input<'_>,
        read: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        if self.is_answered {
            input.answering(read)
        } else {
            input.lending(read)
        }
    }

    fn place<Value: Forget>(&self, value: Value, changed: Option<Changed>) -> *mut Value {
        let at = Box::into_raw(Box::new(value));
        self.places.borrow_mut().push(Place {
            at: at.cast(),
            forget: forget_place::<Value>,
            walk: walk_place::<Value>,
            changed,
        });
        at
    }

    /// Holds `value` until the holder is dropped.
    pub fn hold<'held, Value: Forget + 'held>(&'held self, value: Value) -> &'held Value {
        // SAFETY: the box lives until the holder drops, which the reference does not outlive,
        // and nothing else refers to it to change it.
        unsafe { &*self.place(value, None) }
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

    /// Holds elements as `hold_shared` holds a value, the first `plain` of which hold no cell.
    fn hold_elements<'held, Element: Forget + 'held>(
        &'held self,
        elements: Vec<Element>,
        reading: Reading,
        plain: usize,
    ) -> Result<&'held [Element], Malformed> {
        let (numbers, lent) = reading.found::<Element>()?;
        if let Some(lent) = lent {
            let length = elements.len();
            cells::discard(elements);
            // SAFETY: the elements are of a slice lent already, where the first with a cell in it
            // is the one found, and the loan of its cells holds them all.
            return Ok(unsafe { slice::from_raw_parts(lent.sub(plain), length) });
        }
        let elements = self.hold(LentVec(elements)).0.as_slice();
        if !numbers.is_empty() {
            self.cells.borrow_mut().extend_from_slice(&numbers);
            cells::place_elements(elements, numbers);
        }
        Ok(elements)
    }

    /// Holds `value` for the function to change, and for what it leaves to be given back.
    pub fn hold_changed<'held, Value: Give + Forget + 'held>(
        &'held self,
        value: Value,
    ) -> Changing<'held, Value> {
        Changing {
            at: self.place(value, Some(give_place::<Value>)),
            held: PhantomData,
        }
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
    pub fn locate(&self, target: Target) -> Option<(u32, Vec<u32>, Option<(u64, u64)>)> {
        let places = self.places.borrow();
        let changed = places.iter().filter(|place| place.changed.is_some());
        changed.zip(0_u32..).find_map(|(place, index)| {
            let mut walker = Walker::locating(target);
            // SAFETY: the box is held until the holder gives it back, which it has not yet.
            unsafe { (place.walk)(place.at, &mut walker) };
            let (path, range) = walker.located()?;
            Some((index, path, range))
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

/// A value held to be changed, by the one reference made to it.
pub struct Changing<'held, Value> {
    at: *mut Value,
    held: PhantomData<&'held mut Value>,
}

impl<'held, Value> Changing<'held, Value> {
    pub fn into_mut(self) -> &'held mut Value {
        // SAFETY: the box lives as long as the holder, which the reference does not outlive, and
        // this is the only way to it until the holder gives it back.
        unsafe { &mut *self.at }
    }
}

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
        let elements = held.lending(input, |input| {
            let length = input.length()?;
            take_elements(input, length, |input| {
                let element = Self::lend(input, held)?;
                if !reading.any() {
                    plain = plain.saturating_add(1);
                }
                Ok(element)
            })
        })?;
        held.hold_elements(elements, reading, plain)
    }

    /// The elements of a slice behind a mutable reference, as `lend_changed` lends one value.
    fn lend_elements_changed(
        input: &mut Input<'_>,
        held: &'held Held,
    ) -> Result<&'held mut [Self], Malformed>
    where
        Self: Give + Forget + 'held,
    {
        let elements = input.giving_up(|input| LentVec::read(input, held))?;
        Ok(held.hold_changed(elements).into_mut().0.as_mut_slice())
    }
}

impl<'held, Value: Lent<'held> + Forget> Lent<'held> for &'held Value {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        Value::lend_shared(input, held)
    }
}

impl<'held, Value: Lent<'held> + Give + Forget> Lent<'held> for &'held mut Value {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        // One a cell holds is the place it refers to, kept for as long as the cell holds it.
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            // One the island keeps changes where it is, which the program's place goes on naming.
            if let Some(kept) = Value::referred(input)? {
                return cells::referred::kept_place(number, waits, kept);
            }
            if waits {
                return Value::lend(input, held).map(|value| held.hold_home(number, value));
            }
            return cells::referred::read_numbered(
                number,
                waits,
                input,
                |input| Value::lend(input, held),
                None,
            );
        }
        Value::lend_changed(input, held)
    }
}

/// A value of a place of the program's a moved cell refers to, which goes home among the news
/// under `number` as the holder lets go of it: the call is over, and the borrow with it.
struct Homed<Value: Give + Forget> {
    number: u64,
    value: Value,
}

impl<Value: Give + Forget> Forget for Homed<Value> {
    fn forget(self) {
        let Homed { number, value } = self;
        cells::went_home(number, |output| value.give(output));
    }

    fn walk(&self, walker: &mut Walker) {
        self.value.walk(walker);
    }
}

impl Held {
    /// Holds `value`, of the place `number` of a moved cell, until it goes home.
    fn hold_home<'held, Value: Give + Forget + 'held>(
        &'held self,
        number: u64,
        value: Value,
    ) -> &'held mut Value {
        let at = self.place(Homed { number, value }, None);
        // SAFETY: the box lives until the holder drops, which the reference does not outlive,
        // and the reference is the one way to it.
        unsafe { &mut (*at).value }
    }
}

/// Text as a borrow of it crosses, which has no room beyond it.
pub struct LentString(String);

impl LentString {
    fn read(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let bytes = input.take(length)?;
        let text = std::str::from_utf8(bytes).map_err(|_| Malformed::Text)?;
        Ok(LentString(text.to_owned()))
    }
}

impl Give for LentString {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        super::Encode::encode(self.0.as_str(), output)
    }
}

impl Forget for LentString {
    fn forget(self) {}

    fn walk(&self, walker: &mut Walker) {
        self.0.walk(walker);
    }
}

impl<'held> Lent<'held> for &'held str {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        let placement = super::allocations::read_placement(input)?;
        let text = LentString::read(input)?;
        match placement {
            Some((allocation, offset)) => {
                let lasting = if held.is_answered {
                    Lasting::Longer
                } else {
                    Lasting::Call
                };
                super::allocations::placed(allocation, offset, &text.0, lasting)
            }
            None => Ok(held.hold(text).0.as_str()),
        }
    }
}

impl<'held> Lent<'held> for &'held mut str {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            if waits {
                super::allocations::skip_placement(input)?;
                let text = held.hold_home(number, LentString::read(input)?);
                return Ok(text.0.as_mut_str());
            }
            return cells::referred::read_text_numbered(number, waits, input, None);
        }
        super::allocations::skip_placement(input)?;
        LentString::read(input).map(|text| held.hold_changed(text).into_mut().0.as_mut_str())
    }
}

/// Elements as a borrow of a slice crosses: no room beyond them, and no layout.
pub struct LentVec<Element>(Vec<Element>);

impl<'held, Element: Lent<'held>> LentVec<Element> {
    fn read(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        let length = input.length()?;
        take_elements(input, length, |input| Element::lend(input, held)).map(LentVec)
    }
}

/// Each element is moved, as a slice lent to change writes them back.
impl<Element: Give> Give for LentVec<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.0.len(), output)?;
        self.0
            .into_iter()
            .try_for_each(|element| element.give(output))
    }
}

impl<Element: Forget> Forget for LentVec<Element> {
    fn forget(self) {
        self.0.forget();
    }

    fn walk(&self, walker: &mut Walker) {
        self.0.walk(walker);
    }
}

impl<'held, Element: Lent<'held> + Forget> Lent<'held> for &'held [Element] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        Element::lend_elements(input, held)
    }
}

impl<'held, Element: Lent<'held> + Give + Forget> Lent<'held> for &'held mut [Element] {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        if cells::referred::in_cell() {
            let (number, waits) = cells::referred::numbered(input)?;
            if waits {
                let elements = held.hold_home(number, LentVec::read(input, held)?);
                return Ok(elements.0.as_mut_slice());
            }
            return cells::referred::read_slice_numbered(
                number,
                waits,
                input,
                |input| Element::lend(input, held),
                None,
            );
        }
        Element::lend_elements_changed(input, held)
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
    bool,
    char,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    String,
    Box<str>,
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
