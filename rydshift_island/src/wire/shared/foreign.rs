//! An allocation one crate's island shares with the program, lent or handed to another crate's
//! island. Every crate's island is in the program's memory, so the other holds references to the
//! allocation where it is: the program asks the first for its pointer (`Act::Where`), or for one
//! of the references the first holds for it (`Act::Surrender*`), and writes the second the pointer
//! in place of the value (`FOREIGN`), uncounted. The second gives one back as any of its own, and
//! the program, finding by the pointer that it is one it lent, has it surrender the reference and
//! the first adopt it (`Act::Adopt*`), which holds it for the program from then on.

use crate::__rydshift_extern_core::mem::{MaybeUninit, size_of};
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Links, Malformed, TooLong};

/// What follows a strong reference's link in place of the value, where another crate's island
/// holds the allocation: the pointer to it.
pub(super) const FOREIGN: u8 = 2;

/// What follows a weak reference's link in place of what of the value follows, likewise.
pub(super) const FOREIGN_WEAK: u8 = 3;

/// The most words a pointer is, with its metadata.
const WORDS: usize = 2;

/// Which of an allocation's counts a reference is counted by.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Counted {
    Strong,
    Weak,
}

/// What the program asks of a link about an allocation it lends another crate's island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// The pointer to the allocation.
    Where,
    /// One of the strong references held for the program, whose pointer is written and whose
    /// count goes with it to the other island.
    SurrenderStrong,
    SurrenderWeak,
    /// A strong reference the other island surrendered, by its pointer: held for the program
    /// from now on, with the count it brings.
    AdoptStrong,
    AdoptWeak,
}

impl Act {
    /// The act a change's number names, where it names one.
    pub(super) fn of(number: u8) -> Option<Act> {
        match number {
            6 => Some(Act::Where),
            7 => Some(Act::SurrenderStrong),
            8 => Some(Act::SurrenderWeak),
            9 => Some(Act::AdoptStrong),
            10 => Some(Act::AdoptWeak),
            _ => None,
        }
    }
}

/// Writes `at`, a pointer with whatever metadata it has, as the words it is.
pub(super) fn write_pointer<Value: ?Sized>(
    at: *const Value,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    let size = size_of::<*const Value>();
    let mut words = [0_usize; WORDS];
    if size > size_of::<[usize; WORDS]>() {
        return Err(TooLong(size));
    }
    // SAFETY: the pointer is `size` bytes, which fit in the words it is copied into.
    unsafe {
        ptr::copy_nonoverlapping(
            (&raw const at).cast::<u8>(),
            words.as_mut_ptr().cast::<u8>(),
            size,
        );
    }
    let count = size.div_ceil(size_of::<usize>());
    u8::try_from(count)
        .map_err(|_| TooLong(count))?
        .encode(output)?;
    for word in words.iter().take(count) {
        u64::try_from(*word)
            .map_err(|_| TooLong(*word))?
            .encode(output)?;
    }
    Ok(())
}

/// Reads a pointer `write_pointer` wrote, of a value of this type.
pub(super) fn read_pointer<Value: ?Sized>(
    input: &mut Input<'_>,
) -> Result<*const Value, Malformed> {
    let size = size_of::<*const Value>();
    let count = usize::from(u8::decode(input)?);
    if count != size.div_ceil(size_of::<usize>()) || count > WORDS {
        return Err(Malformed::Shared);
    }
    let mut words = [0_usize; WORDS];
    for word in words.iter_mut().take(count) {
        *word = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Shared)?;
    }
    let mut at = MaybeUninit::<*const Value>::uninit();
    // SAFETY: the words are a pointer of this type another crate's island wrote in this memory.
    Ok(unsafe {
        ptr::copy_nonoverlapping(
            words.as_ptr().cast::<u8>(),
            at.as_mut_ptr().cast::<u8>(),
            size,
        );
        at.assume_init()
    })
}

impl Links {
    /// Notes a reference to the allocation at `at` lent uncounted, which another crate's island
    /// shares with the program.
    fn lent_foreign(&mut self, at: usize, counted: Counted) {
        let lent = self.foreign.entry((at, counted)).or_default();
        *lent = lent.saturating_add(1);
    }

    /// Whether a reference lent at `at` is one `lent_foreign` noted: the loan of one is over. A
    /// link of this island's may be of the same allocation, or of one freed where it is, so it
    /// says nothing of the reference; as references of one allocation are alike, as many are
    /// uncounted as were noted, whichever they are.
    fn foreign_over(&mut self, at: usize, counted: Counted) -> bool {
        let Some(lent) = self.foreign.get_mut(&(at, counted)) else {
            return false;
        };
        *lent = lent.saturating_sub(1);
        if *lent == 0 {
            self.foreign.remove(&(at, counted));
        }
        true
    }
}

macro_rules! foreign {
    ($module:ident, $pointer:ident) => {
        pub(super) mod $module {
            use crate::__rydshift_extern_std::vec::Vec;
            use crate::__rydshift_extern_std::$module::{Weak, $pointer as Pointer};

            use super::super::super::held::Held;
            use super::super::link::$module::Link;
            use super::super::pointers::$module::address;
            use super::super::with_links;
            use super::{Act, Counted, Input, Malformed, read_pointer, write_pointer};

            /// A strong reference to the allocation another crate's island holds, as the
            /// program writes it, uncounted: one `lent` is counted by the reference that island
            /// holds for the program, and forgotten as the loan ends (`forgotten`), and one moved
            /// or handed over brings the count that island surrendered.
            pub(in super::super) fn read_strong<Value: ?Sized + Held + 'static>(
                input: &mut Input<'_>,
                lent: bool,
            ) -> Result<Pointer<Value>, Malformed> {
                let at = read_pointer::<Value>(input)?;
                if lent {
                    with_links(|links| links.lent_foreign(address(at), Counted::Strong));
                }
                // SAFETY: `at` is the allocation of a strong reference the program holds through
                // the other island, whose count is this one's, as said above.
                Ok(unsafe { Pointer::from_raw(at) })
            }

            /// A weak reference to it, as `read_strong` reads a strong one.
            pub(in super::super) fn read_weak<Value: ?Sized + Held + 'static>(
                input: &mut Input<'_>,
                lent: bool,
            ) -> Result<Weak<Value>, Malformed> {
                let at = read_pointer::<Value>(input)?;
                if lent {
                    with_links(|links| links.lent_foreign(address(at), Counted::Weak));
                }
                // SAFETY: as in `read_strong`, of a weak reference.
                Ok(unsafe { Weak::from_raw(at) })
            }

            /// Whether a reference lent that is at `at` is one `read_strong` or `read_weak` read
            /// lent: it is forgotten uncounted as its loan ends.
            pub(in super::super) fn forgotten(at: usize, counted: Counted) -> bool {
                with_links(|links| links.foreign_over(at, counted))
            }

            impl<Value: ?Sized + Held + 'static> Link<Value> {
                /// Does `act` of the allocation another crate's island is lent or handed, and
                /// gives what it answers.
                pub fn foreign(
                    &mut self,
                    act: Act,
                    input: &mut Input<'_>,
                ) -> Result<Vec<u8>, Malformed> {
                    let mut output = Vec::new();
                    let written = match act {
                        Act::Where => match self.anchored() {
                            Some(anchor) => write_pointer(Pointer::as_ptr(&anchor), &mut output),
                            None => {
                                let weak = self.weakly().ok_or(Malformed::Shared)?;
                                write_pointer(weak.as_ptr(), &mut output)
                            }
                        },
                        Act::SurrenderStrong => {
                            let held = self.strong.pop().ok_or(Malformed::Shared)?;
                            write_pointer(Pointer::into_raw(held), &mut output)
                        }
                        Act::SurrenderWeak => {
                            let held = self.weak.pop().ok_or(Malformed::Shared)?;
                            write_pointer(Weak::into_raw(held), &mut output)
                        }
                        Act::AdoptStrong => {
                            let at = read_pointer::<Value>(input)?;
                            // SAFETY: the other island surrendered this reference uncounted, so
                            // its count is the one held here.
                            self.strong.push(unsafe { Pointer::from_raw(at) });
                            Ok(())
                        }
                        Act::AdoptWeak => {
                            let at = read_pointer::<Value>(input)?;
                            // SAFETY: as for a strong reference.
                            self.weak.push(unsafe { Weak::from_raw(at) });
                            Ok(())
                        }
                    };
                    written.map_err(|_| Malformed::Shared)?;
                    Ok(output)
                }
            }
        }
    };
}

foreign!(sync, Arc);
foreign!(rc, Rc);
