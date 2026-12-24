//! A mutable reference in what a cell holds, which crosses as the place it refers to: its number,
//! whether the program waits for it among the news, then the value there. One of a place of the
//! program's is read into a box the island keeps for the rest of the run, and written with that
//! number; the program puts what comes back with it in the place. The value moves out of the box
//! as it goes, so the box holds no strong reference the program's does not, and the next read
//! writes one into it again. One of a place of the island's is shown, which the island owns. One a moved cell holds is
//! written among the news as the call is over, as the program's borrow of the place ends with the
//! call where nothing else of the program's holds the cell. One of a place of the island's is
//! written with the number its address makes, and read back into that place.

use crate::__rydshift_extern_core::cell::{Cell, RefCell};
use crate::__rydshift_extern_core::{ptr, str};
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{string::String, thread_local, vec::Vec};

use super::super::input::RunLength;
use super::super::parts::take_elements;
use super::super::shared::showing;
use super::super::{Decode, Encode, Forget, Give, Input, Malformed, TooLong};
use super::went_home;

/// What writes the value of a place the program waits for among the news.
type Home = Box<dyn FnOnce(&mut Vec<u8>) -> Result<(), TooLong>>;

/// What writes the value at an address and length among the news.
pub type Homing = fn(usize, usize, &mut Vec<u8>) -> Result<(), TooLong>;

/// The numbers of the island's places have this bit set.
const ISLAND_PLACE: u64 = 1 << 63;

thread_local! {
    /// How deep what is read or written is within the value of a cell.
    static CELLED: Cell<usize> = const { Cell::new(0) };
    /// The places the program waits for among the news, by number.
    static HOMES: RefCell<Vec<(u64, Home)>> = const { RefCell::new(Vec::new()) };
}

/// The boxes the island keeps the values of the program's places in, by number and by address,
/// and those whose value went to the program, by address.
struct Places {
    numbers: BTreeMap<usize, u64>,
    addresses: BTreeMap<u64, usize>,
    vacant: BTreeSet<usize>,
}

static PLACES: Mutex<Places> = Mutex::new(Places {
    numbers: BTreeMap::new(),
    addresses: BTreeMap::new(),
    vacant: BTreeSet::new(),
});

/// `body`, which reads or writes the value of a cell.
pub fn celled<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Lowers the depth as the body ends, however it ends.
    struct Within;
    impl Drop for Within {
        fn drop(&mut self) {
            CELLED.with(|depth| depth.set(depth.get().saturating_sub(1)));
        }
    }
    CELLED.with(|depth| depth.set(depth.get().saturating_add(1)));
    let _within = Within;
    body()
}

/// Whether what is read or written now is within the value of a cell.
pub fn in_cell() -> bool {
    CELLED.with(|depth| depth.get() > 0)
}

/// How many cells' values deep what is read or written now is.
pub fn depth() -> usize {
    CELLED.with(Cell::get)
}

/// `body`, which lets go of copies read within a cell's value whose places another copy still
/// refers to, so it leaves those places as they are.
pub fn uncelled<Answer>(body: impl FnOnce() -> Answer) -> Answer {
    /// Puts the depth back as the body ends, however it ends.
    struct Restored(usize);
    impl Drop for Restored {
        fn drop(&mut self) {
            CELLED.with(|depth| depth.set(self.0));
        }
    }
    let _restored = Restored(CELLED.with(|depth| depth.replace(0)));
    body()
}

/// Writes among the news the places of the program the call read, which the program waits for.
pub fn send_home() {
    for (number, home) in HOMES.with(|homes| homes.take()) {
        went_home(number, home);
    }
}

/// The number of a place, and whether the program waits for it among the news.
pub fn numbered(input: &mut Input<'_>) -> Result<(u64, bool), Malformed> {
    let number = u64::decode(input)?;
    match u8::decode(input)? {
        0 => Ok((number, false)),
        1 if number & ISLAND_PLACE == 0 => Ok((number, true)),
        _ => Err(Malformed::Cell),
    }
}

/// Has the place `number` at `at` written among the news by `home` where the program waits for it.
fn waited(
    number: u64,
    waits: bool,
    home: Option<Homing>,
    at: usize,
    length: usize,
) -> Result<(), Malformed> {
    match (waits, home) {
        (false, _) => Ok(()),
        (true, Some(home)) => {
            HOMES.with(|homes| {
                homes.borrow_mut().push((
                    number,
                    Box::new(move |output: &mut Vec<u8>| home(at, length, output)),
                ));
            });
            Ok(())
        }
        // What lends a cell that moves holds the places it waits for itself (`lend.rs`).
        (true, None) => Err(Malformed::Cell),
    }
}

/// Writes the value at `at`, which a place of the program's keeps, and moves it out of the box.
pub fn home_of<Value: Give>(
    at: usize,
    _length: usize,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    vacated(at);
    // SAFETY: `at` is a box the island keeps for the rest of the run, of this type, which holds a
    // value: nothing reaches the box again before a read writes one into it.
    unsafe { ptr::read(ptr::with_exposed_provenance::<Value>(at)) }.give(output)
}

/// Writes where the value at `at` is kept, which a place of the program's holds: it changed there.
pub fn home_of_kept<Value>(at: usize, _length: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    super::super::handle::Address(super::super::homes::home_of::<Value>(at)).encode(output)
}

/// Writes the elements at `at`, which a place of the program's keeps.
pub fn home_of_slice<Element: Encode>(
    at: usize,
    length: usize,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    let place = ptr::slice_from_raw_parts(ptr::with_exposed_provenance::<Element>(at), length);
    // SAFETY: as for `home_of`.
    unsafe { &*place }.encode(output)
}

/// Writes the text at `at`, which a place of the program's keeps.
pub fn home_of_text(at: usize, length: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let place = ptr::slice_from_raw_parts(ptr::with_exposed_provenance::<u8>(at), length);
    // SAFETY: as for `home_of`; what is there is text.
    let bytes = unsafe { &*place };
    // The place is the island's own box, which is no copy of a program's allocation.
    super::super::allocations::write_unplaced(output)?;
    super::super::encode_length(bytes.len(), output)?;
    output.extend_from_slice(bytes);
    Ok(())
}

/// Where the place `number` names is in the island, if it is there yet.
fn address(number: u64) -> Result<Option<usize>, Malformed> {
    if number & ISLAND_PLACE != 0 {
        return usize::try_from(number & !ISLAND_PLACE)
            .map(Some)
            .map_err(|_| Malformed::Cell);
    }
    Ok(with_places(|places| places.addresses.get(&number).copied()))
}

fn with_places<Answer>(body: impl FnOnce(&mut Places) -> Answer) -> Answer {
    body(&mut PLACES.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Notes the box at `at` as holding no value: it went to the program.
fn vacated(at: usize) {
    with_places(|places| places.vacant.insert(at));
}

/// Whether the box at `at` holds no value, which it holds again from now on.
fn filled(at: usize) -> bool {
    with_places(|places| places.vacant.remove(&at))
}

/// The number of the program's place the box at `at` keeps, where it keeps one.
fn program_place(at: usize) -> Option<u64> {
    with_places(|places| places.numbers.get(&at).copied())
}

/// Notes the box at `at` as where the island keeps the program's place `number`.
fn kept<Value: ?Sized>(kept: *mut Value, number: u64) {
    let at = kept.cast::<()>().expose_provenance();
    with_places(|places| {
        places.numbers.insert(at, number);
        places.addresses.insert(number, at);
    });
}

/// A mutable reference a cell holds to `kept`, a value the island keeps, which changes where it is.
/// The program's place `number` holds it, and goes on naming it as it comes back.
///
/// # Safety
///
/// `kept_at` points to a live value the island keeps, which nothing reaches but the reference
/// made here for as long as the cell holds it.
pub unsafe fn kept_place<'place, Value>(
    number: u64,
    waits: bool,
    kept_at: *mut Value,
) -> Result<&'place mut Value, Malformed> {
    if number & ISLAND_PLACE == 0 {
        kept(kept_at, number);
        waited(
            number,
            waits,
            Some(home_of_kept::<Value>),
            kept_at.expose_provenance(),
            1,
        )?;
    }
    // SAFETY: the caller holds that the value lives, and only the reference reaches it while the
    // cell holds it.
    Ok(unsafe { &mut *kept_at })
}

/// Forgets the program's place a value the island kept at `at` was in, as the host lets it go.
pub fn let_go(at: usize) {
    with_places(|places| {
        if let Some(number) = places.numbers.remove(&at) {
            places.addresses.remove(&number);
        }
    });
}

/// Reads a mutable reference a cell holds, the value it refers to by `value`.
pub fn read<'place, 'bytes, Value>(
    input: &mut Input<'bytes>,
    value: impl FnOnce(&mut Input<'bytes>) -> Result<Value, Malformed>,
    home: Option<Homing>,
) -> Result<&'place mut Value, Malformed> {
    let (number, waits) = numbered(input)?;
    read_numbered(number, waits, input, value, home)
}

/// As `read`, of the place `number` names, which `numbered` read.
pub fn read_numbered<'place, 'bytes, Value>(
    number: u64,
    waits: bool,
    input: &mut Input<'bytes>,
    value: impl FnOnce(&mut Input<'bytes>) -> Result<Value, Malformed>,
    home: Option<Homing>,
) -> Result<&'place mut Value, Malformed> {
    let value = value(input)?;
    if let Some(at) = address(number)? {
        let place = ptr::with_exposed_provenance_mut::<Value>(at);
        // SAFETY: the number is of a place of this type, which holds a value still: writing one
        // leaves it where it is. Nothing reaches it meanwhile, as the reference is the one way to it.
        if filled(at) {
            // SAFETY: as above; its value went to the program, so nothing is written over.
            unsafe { ptr::write(place, value) };
        } else {
            // SAFETY: as above.
            *unsafe { &mut *place } = value;
        }
        // SAFETY: as above.
        return Ok(unsafe { &mut *place });
    }
    let boxed = Box::into_raw(Box::new(value));
    kept(boxed, number);
    waited(number, waits, home, boxed.expose_provenance(), 1)?;
    // SAFETY: the box is kept for the rest of the run, and the reference is the one way to it.
    Ok(unsafe { &mut *boxed })
}

/// Reads a mutable reference to elements a cell holds, each element by `element`.
pub fn read_slice<'place, Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
    home: Option<Homing>,
) -> Result<&'place mut [Element], Malformed> {
    let (number, waits) = numbered(input)?;
    read_slice_numbered(number, waits, input, element, home)
}

/// As `read_slice`, of the place `number` names, which `numbered` read.
pub fn read_slice_numbered<'place, Element>(
    number: u64,
    waits: bool,
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
    home: Option<Homing>,
) -> Result<&'place mut [Element], Malformed> {
    let RunLength { length, .. } = input.run_length()?;
    let elements = take_elements(input, length, element)?;
    if let Some(at) = address(number)? {
        let place =
            ptr::slice_from_raw_parts_mut(ptr::with_exposed_provenance_mut::<Element>(at), length);
        let vacant = filled(at);
        // SAFETY: as for `read`: the elements are of a place whose length a mutable reference
        // cannot change, which the program wrote them back with.
        let place = unsafe { &mut *place };
        for (slot, element) in place.iter_mut().zip(elements) {
            if vacant {
                // SAFETY: the elements went to the program, so nothing is written over.
                unsafe { ptr::write(slot, element) };
            } else {
                *slot = element;
            }
        }
        return Ok(place);
    }
    let boxed = Box::into_raw(elements.into_boxed_slice());
    kept(boxed, number);
    waited(
        number,
        waits,
        home,
        boxed.cast::<Element>().expose_provenance(),
        length,
    )?;
    // SAFETY: as for `read`.
    Ok(unsafe { &mut *boxed })
}

/// Reads a mutable reference to text a cell holds.
pub fn read_text<'place>(
    input: &mut Input<'_>,
    home: Option<Homing>,
) -> Result<&'place mut str, Malformed> {
    let (number, waits) = numbered(input)?;
    read_text_numbered(number, waits, input, home)
}

/// As `read_text`, of the place `number` names, which `numbered` read.
pub fn read_text_numbered<'place>(
    number: u64,
    waits: bool,
    input: &mut Input<'_>,
    home: Option<Homing>,
) -> Result<&'place mut str, Malformed> {
    super::super::allocations::skip_placement(input)?;
    let length = input.length()?;
    let text = str::from_utf8(input.take(length)?).map_err(|_| Malformed::Text)?;
    if let Some(at) = address(number)? {
        let place =
            ptr::slice_from_raw_parts_mut(ptr::with_exposed_provenance_mut::<u8>(at), length);
        // SAFETY: as for `read_slice`; what is written there is text, as the place held.
        let place = unsafe { &mut *place };
        place.copy_from_slice(text.as_bytes());
        return str::from_utf8_mut(place).map_err(|_| Malformed::Text);
    }
    let boxed = Box::into_raw(String::from(text).into_boxed_str());
    kept(boxed, number);
    waited(
        number,
        waits,
        home,
        boxed.cast::<u8>().expose_provenance(),
        length,
    )?;
    // SAFETY: as for `read`.
    Ok(unsafe { &mut *boxed })
}

/// Gives the program a mutable reference a cell holds, to `place`, as the reference goes to it:
/// the value of a place of the program's moves out of its box, and one of the island's is shown.
pub fn give<Value: Give + Encode>(place: &mut Value, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let at = ptr::from_mut(place).cast::<()>().expose_provenance();
    let Some(number) = program_place(at) else {
        return showing(|| write(place, output));
    };
    number.encode(output)?;
    0_u8.encode(output)?;
    // The program has the value with the reference, and waits for it no longer.
    HOMES.with(|homes| homes.borrow_mut().retain(|(waited, _)| *waited != number));
    vacated(at);
    // SAFETY: the box holds a value, and nothing reaches it again before a read writes another.
    unsafe { ptr::read(place) }.give(output)
}

/// Lets go of what the value of a place of the program's holds of the program's, as the cell
/// holding the reference goes home while the program still has the value.
pub fn forget<Value: Forget>(place: &mut Value) {
    let at = ptr::from_mut(place).cast::<()>().expose_provenance();
    if program_place(at).is_none() {
        return;
    }
    vacated(at);
    // SAFETY: as for `give`.
    unsafe { ptr::read(place) }.forget();
}

/// Writes a mutable reference a cell holds, to `place`.
pub fn write<Value: Encode + ?Sized>(place: &Value, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let at = ptr::from_ref(place).cast::<()>().expose_provenance();
    let number = match with_places(|places| places.numbers.get(&at).copied()) {
        Some(number) => number,
        None => u64::try_from(at).map_err(|_| TooLong(at))? | ISLAND_PLACE,
    };
    number.encode(output)?;
    0_u8.encode(output)?;
    place.encode(output)
}
