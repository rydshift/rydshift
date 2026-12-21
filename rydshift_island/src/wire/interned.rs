//! What a reference read from the program refers to where nothing says how long the island holds it:
//! a `&'static str`, a `&'static [&'static str]`, or a reference a cell holds. It is kept for the
//! rest of the run, once for each type and the bytes it was read of, so what is kept grows with the
//! values read and not with the reads. Nothing behind one changes but through cells, so each reader
//! may share it. One with cells in it is lent them for the rest of the run, and kept once for them,
//! where they are found again.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_core::{ptr, slice};
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};

use super::allocations::Lasting;
use super::cells::{self, Reading, type_of};
use super::{Decode, Forget, Input, Malformed};

/// Where a value kept for the rest of the run is, and how many elements it has.
#[derive(Clone, Copy)]
struct Kept {
    at: usize,
    length: usize,
}

/// What is kept of each type, by the bytes it was written as.
type KeptOfTypes = BTreeMap<TypeId, BTreeMap<Box<[u8]>, Kept>>;

static KEPT: Mutex<KeptOfTypes> = Mutex::new(BTreeMap::new());

/// What was kept of the value of type `Named` written as `bytes`, or what `keep` keeps of it.
fn kept<Named: ?Sized>(
    bytes: &[u8],
    keep: impl FnOnce() -> Result<Kept, Malformed>,
) -> Result<Kept, Malformed> {
    // A map changed only by whole insertions is whole even where a holder panicked.
    let find = |kept: &KeptOfTypes| kept.get(&type_of::<Named>())?.get(bytes).copied();
    if let Some(found) = find(&KEPT.lock().unwrap_or_else(PoisonError::into_inner)) {
        return Ok(found);
    }
    // Read while nothing is locked, as it may hold references of its own.
    let made = keep()?;
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let of_type = kept.entry(type_of::<Named>()).or_default();
    Ok(*of_type.entry(Box::from(bytes)).or_insert(made))
}

/// The bytes `read` reads of `input`, and what it gives.
fn reading<'bytes, Read>(
    input: &mut Input<'bytes>,
    read: impl FnOnce(&mut Input<'bytes>) -> Result<Read, Malformed>,
) -> Result<(&'bytes [u8], Read), Malformed> {
    let before = input.rest();
    let value = read(input)?;
    let length = before.len().saturating_sub(input.rest().len());
    Ok((before.get(..length).unwrap_or_default(), value))
}

impl Decode for &str {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let placement = super::allocations::read_placement(input)?;
        let length = input.length()?;
        let text = std::str::from_utf8(input.take(length)?).map_err(|_| Malformed::Text)?;
        if let Some((allocation, offset)) = placement {
            return super::allocations::placed(allocation, offset, text, Lasting::Longer);
        }
        let found = kept::<str>(text.as_bytes(), || {
            let leaked: &'static mut str = Box::leak(Box::from(text));
            Ok(Kept {
                at: leaked.as_mut_ptr().expose_provenance(),
                length,
            })
        })?;
        // SAFETY: the bytes are those of text, kept for the rest of the run.
        Ok(unsafe {
            std::str::from_utf8_unchecked(slice::from_raw_parts(
                ptr::with_exposed_provenance(found.at),
                found.length,
            ))
        })
    }
}

impl<Element: Decode + Forget> Decode for &[Element] {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let (bytes, read) = reading(input, Box::<[Element]>::decode)?;
        let mut read = Some(read);
        let found = kept::<[Element]>(bytes, || {
            let leaked: &mut [Element] = Box::leak(read.take().unwrap_or_default());
            Ok(Kept {
                at: leaked.as_mut_ptr().expose_provenance(),
                length: leaked.len(),
            })
        })?;
        if let Some(unkept) = read {
            unkept.forget();
        }
        // SAFETY: the elements are those kept for the rest of the run of this type, whatever it
        // borrows, which is kept as long.
        Ok(unsafe { slice::from_raw_parts(ptr::with_exposed_provenance(found.at), found.length) })
    }
}

impl<Value: Decode + Forget> Decode for &Value {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        // One the island keeps is borrowed where it is, which the host goes on holding as long.
        if let Some(kept) = Value::referred(input)? {
            // SAFETY: the host holds the value for as long as what holds the reference lives.
            return Ok(unsafe { &*kept.cast_const() });
        }
        let lent = Reading::begin();
        let (bytes, read) = reading(input, Value::decode)?;
        let (numbers, found) = lent.found::<Value>()?;
        if let Some(found) = found {
            cells::discard(read);
            // SAFETY: the value is kept where its cells are, for the rest of the run.
            return Ok(unsafe { &*found });
        }
        if !numbers.is_empty() {
            let kept: *const Value = Box::into_raw(Box::new(read));
            // SAFETY: the box is kept for the rest of the run, whatever the value borrows, which
            // is kept as long.
            let kept = unsafe { &*kept };
            cells::place(kept, numbers);
            return Ok(kept);
        }
        let mut read = Some(read);
        let found = kept::<Value>(bytes, || {
            let value = read.take().ok_or(Malformed::Cell)?;
            let leaked: *mut Value = Box::into_raw(Box::new(value));
            Ok(Kept {
                at: leaked.expose_provenance(),
                length: 1,
            })
        })?;
        if let Some(unkept) = read {
            unkept.forget();
        }
        // SAFETY: as for a slice of them.
        Ok(unsafe { &*ptr::with_exposed_provenance(found.at) })
    }
}
