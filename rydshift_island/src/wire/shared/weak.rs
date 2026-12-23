//! How a weak reference crosses: whether it points anywhere, then its link, whether it is lent for
//! the call, what of the value follows, and the strong and weak references the program holds once it
//! has handed this one over. The island writes no value after one: the program asks for it as it
//! upgrades the reference.

use super::super::cells::Walker;
use super::super::forget::Forget;
use super::super::held::Held;
use super::super::lend::{self, Lent};
use super::super::{Decode, Encode, Give, Input, Malformed, TooLong};
use super::aliased::aliased;
use super::{Entry, Links, foreign, is_showing, link, pointers, with_links};

/// What of the value follows a weak reference the program writes.
enum Following {
    /// Nothing: the island has read the link.
    Nothing,
    Value,
    /// Nothing: no strong reference was left as the program first wrote the link.
    Dropped,
    /// The pointer, where another crate's island holds the allocation (`foreign.rs`).
    Foreign,
}

impl Decode for Following {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(Following::Nothing),
            1 => Ok(Following::Value),
            2 => Ok(Following::Dropped),
            foreign::FOREIGN_WEAK => Ok(Following::Foreign),
            _ => Err(Malformed::Shared),
        }
    }
}

macro_rules! weak {
    ($module:ident, $pointer:ident, $dead:ident) => {
        pub mod $module {
            use crate::__rydshift_extern_std::convert::TryFrom;
            use crate::__rydshift_extern_std::$module::{Weak, $pointer as Pointer};
            use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

            use super::foreign::$module::{forgotten, read_weak};
            use super::link::$module::Link;
            use super::pointers::$module::{address, begin, found, is_read, linked, read_first};
            use super::{
                Decode, Encode, Entry, Following, Forget, Give, Held, Input, Lent, Links,
                Malformed, TooLong, Walker, aliased, is_showing, lend, with_links,
            };

            /// A weak reference of link `number`, whose value was dropped before the program wrote
            /// the link, of which it holds `weak` others.
            fn dropped<Value: ?Sized + Held + 'static>(
                number: u64,
                weak: u64,
                extent: usize,
            ) -> Result<Weak<Value>, Malformed> {
                with_links(|links| {
                    if found::<Value>(links, number).is_none() {
                        let dead = Value::$dead(extent);
                        let made: Link<Value> = Link::default();
                        links.name(number, address(dead.as_ptr()), Entry(Box::new(made)));
                        let link = found::<Value>(links, number).ok_or(Malformed::Shared)?;
                        let others = usize::try_from(weak).map_err(|_| Malformed::Shared)?;
                        link.weak.resize_with(others, || Weak::clone(&dead));
                        return Ok(dead);
                    }
                    let link = found::<Value>(links, number).ok_or(Malformed::Shared)?;
                    link.taken_weak()
                })
            }

            impl<Value: ?Sized + Held + 'static> Decode for Weak<Value>
            where
                Weak<Value>: Dangling,
            {
                fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                    if !bool::decode(input)? {
                        return Weak::dangling().ok_or(Malformed::Shared);
                    }
                    let number = u64::decode(input)?;
                    let lent = bool::decode(input)?;
                    let held = match Following::decode(input)? {
                        Following::Foreign => return read_weak(input, lent),
                        Following::Dropped => {
                            let (_, weak): (u64, u64) = Decode::decode(input)?;
                            dropped(number, weak, Value::dropped_extent(input)?)?
                        }
                        Following::Nothing => {
                            let _counted: (u64, u64) = Decode::decode(input)?;
                            let named = with_links(|links| {
                                let link = found::<Value>(links, number)?;
                                (link.reserved.is_some()).then(|| link.taken_weak())
                            });
                            match named {
                                // It is inside the value it points to, which is being read.
                                Some(inside) => inside?,
                                None => {
                                    is_read::<Value>(number, false, input)?;
                                    taken(number)?
                                }
                            }
                        }
                        Following::Value => {
                            is_read::<Value>(number, true, input)?;
                            let value = read_first::<Value>(input, number)?;
                            let counts = Decode::decode(input)?;
                            let handed = Pointer::downgrade(&value);
                            with_links(|links| begin(links, number, &value, counts))?;
                            // Where another thread let go of the program's last one since, the
                            // value is dropped here.
                            drop(value);
                            handed
                        }
                    };
                    if lent {
                        with_links(|links| {
                            if let Some(link) = found::<Value>(links, number) {
                                link.shown_weak = Some(held.as_ptr());
                            }
                        });
                    }
                    Ok(held)
                }

                /// One a cell holds a reference to is the program's, held for it again at once:
                /// the reference borrows one that counts nothing.
                fn borrowed(input: &mut Input<'_>) -> Result<Option<*const Self>, Malformed> {
                    let held = Self::decode(input)?;
                    let at = held.as_ptr();
                    held.forget();
                    Ok(Some(
                        aliased::<Self>(
                            at.cast::<u8>().addr(),
                            |found: &Self| {
                                crate::__rydshift_extern_core::ptr::eq(found.as_ptr(), at)
                            },
                            // SAFETY: the program holds a weak reference to the allocation for as
                            // long as the borrow lasts, and the one made is never dropped.
                            || unsafe { Weak::from_raw(at) },
                        )
                        .cast_const(),
                    ))
                }
            }

            fn taken<Value: ?Sized + Held + 'static>(
                number: u64,
            ) -> Result<Weak<Value>, Malformed> {
                with_links(|links| {
                    found::<Value>(links, number)
                        .ok_or(Malformed::Shared)?
                        .taken_weak()
                })
            }

            /// A weak reference that points nowhere, which `Weak::new` makes of a sized type. None
            /// of a type whose metadata no pointer to nowhere has, of which the program holds no
            /// such reference.
            pub trait Dangling: Sized {
                fn dangling() -> Option<Self>;
            }

            impl<Value> Dangling for Weak<Value> {
                fn dangling() -> Option<Self> {
                    Some(Weak::new())
                }
            }

            impl Dangling for Weak<str> {
                fn dangling() -> Option<Self> {
                    let nowhere: *const [u8] = Weak::<[u8; 0]>::new().into_raw();
                    // SAFETY: a pointer to nowhere names no allocation, whatever it points to.
                    Some(unsafe { Weak::from_raw(nowhere as *const str) })
                }
            }

            impl<Element> Dangling for Weak<[Element]> {
                fn dangling() -> Option<Self> {
                    Some(Weak::<[Element; 0]>::new())
                }
            }

            impl<'held, Value: ?Sized + Held + 'static> Lent<'held> for Weak<Value>
            where
                Weak<Value>: Dangling,
            {
                fn lend(
                    input: &mut Input<'_>,
                    _held: &'held lend::Held,
                ) -> Result<Self, Malformed> {
                    Self::decode(input)
                }
            }

            /// The link of where `at` points, or none where it points nowhere.
            fn pointed<Value: ?Sized + Held + 'static>(
                links: &mut Links,
                at: *const Value,
            ) -> Option<u64> {
                let at = address(at);
                (at != usize::MAX).then(|| linked::<Value>(links, at))
            }

            fn write(number: Option<u64>, output: &mut Vec<u8>) -> Result<(), TooLong> {
                number.is_some().encode(output)?;
                number.map_or(Ok(()), |number| number.encode(output))
            }

            impl<Value: ?Sized + Held + 'static> Give for Weak<Value> {
                fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    let number = with_links(|links| {
                        let number = pointed::<Value>(links, self.as_ptr())?;
                        if let Some(link) = found::<Value>(links, number) {
                            link.weak.push(self);
                        }
                        Some(number)
                    });
                    write(number, output)
                }
            }

            /// As a strong reference is written, the program holding it unless it is shown.
            impl<Value: ?Sized + Held + 'static> Encode for Weak<Value> {
                fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    if !is_showing() {
                        return Weak::clone(self).give(output);
                    }
                    let number = with_links(|links| {
                        let number = pointed::<Value>(links, self.as_ptr())?;
                        if let Some(link) = found::<Value>(links, number) {
                            link.shown_weak = Some(self.as_ptr());
                        }
                        Some(number)
                    });
                    write(number, output)
                }
            }

            impl<Value: ?Sized + Held + 'static> Forget for Weak<Value> {
                fn forget(self) {
                    let at = address(self.as_ptr());
                    if forgotten(at, super::foreign::Counted::Weak) {
                        // Counted by the reference the other island holds for the program.
                        return crate::__rydshift_extern_core::mem::forget(self);
                    }
                    with_links(|links| {
                        let number = links.addresses.get(&at).copied();
                        let link = number.and_then(|number| found::<Value>(links, number));
                        let Some(link) = link else { return };
                        if link.relent_weak > 0 {
                            link.relent_weak = link.relent_weak.saturating_sub(1);
                            return;
                        }
                        link.weak.push(self);
                    });
                }

                fn walk(&self, _walker: &mut Walker) {
                    with_links(|links| {
                        let number = pointed::<Value>(links, self.as_ptr());
                        let link = number.and_then(|number| found::<Value>(links, number));
                        if let Some(link) = link {
                            link.shown_weak = Some(self.as_ptr());
                        }
                    });
                }
            }
        }
    };
}

weak!(sync, Arc, dead_arc);
weak!(rc, Rc, dead_rc);
