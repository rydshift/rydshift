//! Where a mutable reference a function gives back refers, in what it was lent to change: the
//! parameter, which of the places that parameter lends to change, in the order the island holds
//! them, and the path of parts down to it, each part by its position among those of what holds
//! it, in the order they cross. The program finds the same place in its own value once what the
//! function left is written back. A slice or text is found by the part that holds its elements or
//! its bytes, and the range of them it is.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::vec::Vec;

use super::cells::type_of;
use super::lend::Held;
use super::{Encode, TooLong};

/// What a mutable reference given back refers to, as it is looked for.
#[derive(Clone, Copy)]
pub struct Target {
    address: usize,
    kind: TypeId,
    /// How many elements or bytes, where the reference is to a slice or to text.
    length: Option<usize>,
}

impl Target {
    /// A sized value of the type `kind` at `address`.
    pub(super) fn sized(address: usize, kind: TypeId) -> Self {
        Target {
            address,
            kind,
            length: None,
        }
    }

    /// Whether the target is what is at `address`, of the type `kind`.
    pub(super) fn is(self, address: usize, kind: TypeId) -> bool {
        self.address == address && self.kind == kind
    }

    /// How many bytes past `start` the target lies, where it does.
    pub(super) fn past(self, start: usize) -> Option<usize> {
        self.address.checked_sub(start)
    }
}

/// What can be referred to mutably and given back: a sized value, a slice or text.
pub trait Placed {
    fn target(&mut self) -> Target;
}

impl<Value> Placed for Value {
    fn target(&mut self) -> Target {
        Target {
            address: ptr::from_mut(self).cast::<()>().addr(),
            kind: type_of::<Value>(),
            length: None,
        }
    }
}

impl<Element> Placed for [Element] {
    fn target(&mut self) -> Target {
        Target {
            address: self.as_mut_ptr().cast::<()>().addr(),
            kind: type_of::<Element>(),
            length: Some(self.len()),
        }
    }
}

impl Placed for str {
    fn target(&mut self) -> Target {
        Target {
            address: self.as_mut_ptr().cast::<()>().addr(),
            kind: type_of::<str>(),
            length: Some(self.len()),
        }
    }
}

/// Where a reference refers, as the host reads it: nowhere for an empty slice or text, which
/// refers to no part; or outside what the function was lent, as what it leaked is, which the
/// program cannot reach.
pub enum Location {
    Nowhere,
    Unlent,
    At {
        parameter: u32,
        place: u32,
        path: Vec<u32>,
        /// The first element or byte and how many, of a slice or text.
        range: Option<(u64, u64)>,
    },
}

impl Encode for Location {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Location::Nowhere => 0_u8.encode(output),
            Location::Unlent => 2_u8.encode(output),
            Location::At {
                parameter,
                place,
                path,
                range,
            } => {
                1_u8.encode(output)?;
                parameter.encode(output)?;
                place.encode(output)?;
                // The positions alone, as a slice's elements: a path has no room to give.
                path.as_slice().encode(output)?;
                range.encode(output)
            }
        }
    }
}

/// Where the target lies in a value: the position of each part on the way to it among those of
/// what holds it, and the elements or bytes it spans there, where it spans some.
pub struct Found {
    pub path: Vec<u32>,
    pub range: Option<(u64, u64)>,
}

/// The search of one value for the target, as the walker visits its parts.
pub struct Locating {
    target: Target,
    /// The position of each part being visited among those of what holds it.
    path: Vec<u32>,
    /// How many parts of each part being visited were visited so far.
    counts: Vec<u32>,
    found: Option<Found>,
}

impl Locating {
    pub(super) fn new(target: Target) -> Self {
        Locating {
            target,
            path: Vec::new(),
            counts: Vec::new(),
            found: None,
        }
    }

    /// Visits a part; whether its own parts are to be visited, after which `leave` is called.
    pub(super) fn enter<Part: ?Sized>(&mut self, part: &Part) -> bool {
        if self.found.is_some() {
            return false;
        }
        if let Some(count) = self.counts.last_mut() {
            self.path.push(*count);
            *count = count.saturating_add(1);
        }
        if self.matched(part) {
            return false;
        }
        self.counts.push(0);
        true
    }

    /// Visits what a part is no more than, as the host holds it: a box's value, a wrapper's.
    /// Whether its own parts are to be visited, as parts of what holds it.
    pub(super) fn pass<Part: ?Sized>(&mut self, part: &Part) -> bool {
        self.found.is_none() && !self.matched(part)
    }

    /// Whether `part` is the target, recording where it is if so.
    fn matched<Part: ?Sized>(&mut self, part: &Part) -> bool {
        let at = ptr::from_ref(part).cast::<()>().addr();
        if at != self.target.address || type_of::<Part>() != self.target.kind {
            return false;
        }
        let range = match self.target.length {
            // An element is found by the part that holds it, and its position there.
            Some(length) => {
                let first = self.path.pop().map_or(0, u64::from);
                Some((first, wide(length)))
            }
            None => None,
        };
        self.found = Some(Found {
            path: self.path.clone(),
            range,
        });
        true
    }

    pub(super) fn leave(&mut self) {
        self.counts.pop();
        self.path.pop();
    }

    /// Text the part being visited holds, which the target may be within.
    pub(super) fn text(&mut self, text: &str) {
        if self.found.is_some() || self.target.kind != type_of::<str>() {
            return;
        }
        let start = text.as_ptr().addr();
        let Some(offset) = self.target.address.checked_sub(start) else {
            return;
        };
        let length = self.target.length.unwrap_or(0);
        if offset.saturating_add(length) <= text.len() {
            // The text is the part being visited, which holds its bytes.
            self.found = Some(Found {
                path: self.path.clone(),
                range: Some((wide(offset), wide(length))),
            });
        }
    }

    pub(super) fn found(self) -> Option<Found> {
        self.found
    }
}

/// A count of the island's, which a pointer as wide as 64 bits holds at most.
fn wide(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Where `placed`, which a function gave back, refers in what the holders `lent` hold for the
/// parameters at their positions.
pub fn located<Referred: Placed + ?Sized>(
    placed: &mut Referred,
    lent: &[(u32, &Held)],
) -> Location {
    let target = placed.target();
    if target.length == Some(0) {
        return Location::Nowhere;
    }
    let found = lent.iter().find_map(|(parameter, held)| {
        let (place, Found { path, range }) = held.locate(target)?;
        Some(Location::At {
            parameter: *parameter,
            place,
            path,
            range,
        })
    });
    found.unwrap_or(Location::Unlent)
}
