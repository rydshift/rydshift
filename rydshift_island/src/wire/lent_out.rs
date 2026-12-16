//! What the island lends the program to change for a call of one of the program's methods. The
//! program may change the value, put another in its place, or keep or drop what it replaced, so
//! the value is the program's while the call runs, and the place is given what the program left
//! there as the call ends, whether it returned or panicked.

use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::io::IoSliceMut;
use crate::__rydshift_extern_std::{boxed::Box, io::Write, vec::Vec};
use crate::__rydshift_extern_std::{ptr, slice};

use super::island_values::{self, Table};
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length, handle};

/// A place lent to the program, whose value is elsewhere until `settle` puts one back.
pub struct LentOut<Back> {
    back: Back,
    is_empty: bool,
}

impl<Back: FnMut(&mut Input<'_>) -> Result<(), Malformed>> LentOut<Back> {
    fn of(back: Back) -> Self {
        LentOut {
            back,
            is_empty: true,
        }
    }

    /// Puts in the place what the program left there, read from `left`.
    pub fn settle(&mut self, left: &mut Input<'_>) -> Result<(), Malformed> {
        (self.back)(left)?;
        self.is_empty = false;
        Ok(())
    }
}

impl<Back> Drop for LentOut<Back> {
    fn drop(&mut self) {
        if self.is_empty {
            // What holds the place would read a value that is gone, so nothing may unwind past it.
            let _unheard = crate::__rydshift_extern_std::io::stderr().write_all(
                b"rydshift: the program gave back nothing of what an island lent it to change\n",
            );
            crate::__rydshift_extern_std::process::abort();
        }
    }
}

/// Lends the value in `place` by its bytes, which `read` reads what the program left of.
pub fn lend<'place, Value: Give, Read: FnMut(&mut Input<'_>) -> Result<Value, Malformed>>(
    place: &'place mut Value,
    input: &mut Vec<u8>,
    mut read: Read,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Value, Read>>,
    TooLong,
> {
    // SAFETY: nothing reads the place until `settle` writes a value there: the process ends
    // where none is written.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let value = read(left)?;
        // SAFETY: the value that was there is another's.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    value.give(input)?;
    Ok(lent)
}

/// Lends the elements in `place` as `lend` lends a value.
pub fn lend_slice<
    'place,
    Element: Give,
    Read: FnMut(&mut Input<'_>) -> Result<Box<[Element]>, Malformed>,
>(
    place: &'place mut [Element],
    input: &mut Vec<u8>,
    mut read: Read,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Element, Read>>,
    TooLong,
> {
    // SAFETY: as in `lend`, for each element.
    let elements: Box<[Element]> = place
        .iter()
        .map(|element| unsafe { ptr::read(element) })
        .collect();
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let elements = read(left)?;
        if elements.len() != place.len() {
            return Err(Malformed::Length);
        }
        for (held, element) in place.iter_mut().zip(Vec::from(elements)) {
            // SAFETY: as in `lend`.
            unsafe { ptr::write(held, element) };
        }
        Ok(())
    });
    elements.give(input)?;
    Ok(lent)
}

/// Lends the text in `place`, which is as long once it is changed.
pub fn lend_str<'place>(
    place: &'place mut str,
    input: &mut Vec<u8>,
) -> Result<LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place>>, TooLong> {
    (*place).encode(input)?;
    Ok(LentOut::of(move |left: &mut Input<'_>| {
        let text = Box::<str>::decode(left)?;
        if text.len() != place.len() {
            return Err(Malformed::Length);
        }
        // SAFETY: the whole text is written over with text as long.
        unsafe { place.as_bytes_mut() }.copy_from_slice(text.as_bytes());
        Ok(())
    }))
}

/// Lends the value in `place` as an island value, whose functions are `table`'s.
pub fn lend_island_value<'place, Kind: Table, Value>(
    place: &'place mut Value,
    table: Kind,
    input: &mut Vec<u8>,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Kind, Value>>,
    TooLong,
> {
    // SAFETY: as in `lend`.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        let value = island_values::take::<Kind, Value>(u64::decode(left)?)?;
        // SAFETY: as in `lend`.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    island_values::give(value, table).encode(input)?;
    Ok(lent)
}

/// Lends the value in `place`, which stays in the island, by its handle.
pub fn lend_kept<'place, Value>(
    place: &'place mut Value,
    input: &mut Vec<u8>,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, Value>>,
    TooLong,
> {
    // SAFETY: as in `lend`.
    let value = unsafe { ptr::read(place) };
    let lent = LentOut::of(move |left: &mut Input<'_>| {
        // SAFETY: the program gives up the value it left, of the place's type, which the island
        // gave it by a handle.
        let value = unsafe { handle::take::<Value>(handle::Address::decode(left)?) };
        // SAFETY: as in `lend`.
        unsafe { ptr::write(place, value) };
        Ok(())
    });
    handle::give(value).encode(input)?;
    Ok(lent)
}

/// Where a buffer of vectored io the program left views: bytes of a buffer the island lent, or
/// bytes of the program's own, which only a buffer that lives as long as the run gives.
enum View {
    Lent {
        buffer: usize,
        start: usize,
        length: usize,
    },
    Own(Box<[u8]>),
}

/// Lends the buffers of vectored io in `place`, as `Read::read_vectored` is handed them: the
/// program writes into their bytes and may change what each element views among them. What it
/// wrote goes back into the buffers, and each element is made a view of what it left there.
pub fn lend_io_slices<'place, 'buffer>(
    place: &'place mut [IoSliceMut<'buffer>],
    input: &mut Vec<u8>,
) -> Result<
    LentOut<impl FnMut(&mut Input<'_>) -> Result<(), Malformed> + use<'place, 'buffer>>,
    TooLong,
> {
    // Where each buffer starts and how long it is, which the program's views are of.
    let buffers: Vec<(*mut u8, usize)> = place
        .iter_mut()
        .map(|buffer| (buffer.as_mut_ptr(), buffer.len()))
        .collect();
    encode_length(place.len(), input)?;
    for buffer in place.iter() {
        (**buffer).encode(input)?;
    }
    Ok(LentOut::of(move |left: &mut Input<'_>| {
        for &(start, length) in &buffers {
            let bytes = Box::<[u8]>::decode(left)?;
            if bytes.len() != length {
                return Err(Malformed::Length);
            }
            // SAFETY: the buffer is borrowed for `'buffer`, which outlives the call, and nothing
            // else reaches its bytes while the program has them.
            unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), start, length) };
        }
        if left.length()? != place.len() {
            return Err(Malformed::Length);
        }
        let mut views = Vec::with_capacity(place.len());
        for _ in 0..place.len() {
            let buffer = usize::try_from(u64::decode(left)?).map_err(|_| Malformed::View)?;
            views.push(if buffer == buffers.len() {
                View::Own(Box::<[u8]>::decode(left)?)
            } else {
                let start = usize::try_from(u64::decode(left)?).map_err(|_| Malformed::View)?;
                let length = usize::try_from(u64::decode(left)?).map_err(|_| Malformed::View)?;
                let within = buffers.get(buffer).is_some_and(|&(_, whole)| {
                    start.checked_add(length).is_some_and(|end| end <= whole)
                });
                if !within {
                    return Err(Malformed::View);
                }
                View::Lent {
                    buffer,
                    start,
                    length,
                }
            });
        }
        if !disjoint(&views) {
            return Err(Malformed::View);
        }
        for (element, view) in place.iter_mut().zip(views) {
            let bytes: &'buffer mut [u8] = match view {
                View::Own(bytes) => Box::leak(bytes),
                View::Lent {
                    buffer,
                    start,
                    length,
                } => match buffers.get(buffer) {
                    // SAFETY: the view lies within the buffer, which lives for `'buffer`, and
                    // no other view reaches its bytes.
                    Some(&(base, _)) => unsafe {
                        slice::from_raw_parts_mut(base.add(start), length)
                    },
                    None => return Err(Malformed::View),
                },
            };
            *element = IoSliceMut::new(bytes);
        }
        Ok(())
    }))
}

/// Whether no two of `views` that hold bytes view the same ones.
fn disjoint(views: &[View]) -> bool {
    let mut lent: Vec<(usize, usize, usize)> = views
        .iter()
        .filter_map(|view| match view {
            View::Lent {
                buffer,
                start,
                length,
            } if *length > 0 => Some((*buffer, *start, *length)),
            View::Lent { .. } | View::Own(_) => None,
        })
        .collect();
    lent.sort_unstable();
    lent.windows(2).all(|pair| match pair {
        [(buffer, start, length), (next, next_start, _)] => {
            buffer != next
                || start
                    .checked_add(*length)
                    .is_some_and(|end| end <= *next_start)
        }
        _ => true,
    })
}
