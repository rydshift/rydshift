//! How a strong reference, an `Arc` or an `Rc`, crosses: handed over, lent, given or shown.

use super::super::cells::{Reading, Walker};
use super::super::forget::Forget;
use super::super::held::{Held, Parted};
use super::super::homes::Leaving;
use super::super::kept::Keeps;
use super::super::lend::{self, Lent};
use super::super::{Decode, Encode, Give, Input, Malformed, TooLong};
use super::aliased::aliased;
use super::{
    Entry, ISLAND_LINK, Links, READ, foreign, is_showing, link, showing, with_links,
    with_links_once,
};

macro_rules! shared {
    ($module:ident, $pointer:ident, $reserve:ident, $fill:ident, $new:ident, $let_go:ident) => {
        pub(super) mod $module {
            use crate::__rydshift_extern_std::$module::$pointer as Pointer;
            use crate::__rydshift_extern_std::{boxed::Box, thread, vec::Vec};

            use super::foreign::{
                self,
                $module::{forgotten, read_strong},
            };
            use super::link::$module::Link;
            use super::{
                Decode, Encode, Entry, Forget, Give, Held, ISLAND_LINK, Input, Keeps, Leaving,
                Lent, Links, Malformed, Parted, READ, Reading, TooLong, Walker, aliased,
                is_showing, lend, showing, with_links, with_links_once,
            };

            /// The link `number`, of an allocation of `Value`.
            pub(in super::super) fn found<Value: ?Sized + Held + 'static>(
                links: &mut Links,
                number: u64,
            ) -> Option<&mut Link<Value>> {
                let entry = links.entries.get_mut(&number)?;
                entry.0.as_any().downcast_mut::<Link<Value>>()
            }

            /// The link of the allocation whose value is at `at`, made where it has none.
            pub(in super::super) fn linked<Value: ?Sized + Held + 'static>(
                links: &mut Links,
                at: usize,
            ) -> u64 {
                let number = links.addresses.get(&at).copied();
                if let Some(number) =
                    number.filter(|number| found::<Value>(links, *number).is_some())
                {
                    return number;
                }
                // One of another type was freed where this one is.
                let number = links.make();
                let made: Link<Value> = Link::default();
                links.name(number, at, Entry(Box::new(made)));
                number
            }

            /// Where the value at `at` is, which names its allocation while it is held.
            pub(in super::super) fn address<Value: ?Sized>(at: *const Value) -> usize {
                at.cast::<u8>().addr()
            }

            /// Reads the value of link `number`, which `is_read` claimed for this thread, into the
            /// allocation the link already names, so a weak reference in the value finds it.
            pub(in super::super) fn read_first<Value: ?Sized + Held + 'static>(
                input: &mut Input<'_>,
                number: u64,
            ) -> Result<Pointer<Value>, Malformed> {
                let reserved = with_links(|links| found::<Value>(links, number)?.reserved);
                let (reading, leaving) = (Reading::begin(), Leaving::begin());
                let held = match (reserved, Value::kept(input)) {
                    (Some(at), Some(_)) => {
                        Value::skip_kept(input)?;
                        // SAFETY: the program gives up the box the value is in, whose one
                        // strong reference this is.
                        unsafe { Pointer::from_raw(at) }
                    }
                    // SAFETY: `at` is what was reserved for this value, filled here alone.
                    (Some(at), None) => unsafe { Value::$fill(at, input.sharing(Value::read)?) },
                    (None, _) => Value::$new(input.sharing(Value::read)?),
                };
                let (cells, homes) = (reading.taken(), leaving.left());
                let at = address(Pointer::as_ptr(&held));
                with_links(|links| {
                    links.addresses.insert(at, number);
                    if let Some(link) = found::<Value>(links, number) {
                        link.cells.clone_from(&cells);
                        link.homes = homes;
                    }
                });
                Value::place(&held, cells);
                Ok(held)
            }

            /// The references the program holds besides the one it hands over, of the `strong`
            /// and `weak` it wrote: those of link `number`, whose value `held` has been read.
            pub(in super::super) fn begin<Value: ?Sized + Held + 'static>(
                links: &mut Links,
                number: u64,
                held: &Pointer<Value>,
                (strong, weak): (u64, u64),
            ) -> Result<(), Malformed> {
                let pending = links.pending.remove(&number).unwrap_or_default();
                let (strong, weak) = pending.held(strong, weak)?;
                let link = found::<Value>(links, number).ok_or(Malformed::Shared)?;
                link.reserved = None;
                link.reading = None;
                link.hold(held, strong, weak);
                READ.notify_all();
                Ok(())
            }

            /// Whether link `number` was read before, or is being by this thread: claimed for it to
            /// read where it was not, and waited for where another thread reads it.
            pub(in super::super) fn is_read<Value: ?Sized + Held + 'static>(
                number: u64,
                has_value: bool,
                input: &Input<'_>,
            ) -> Result<bool, Malformed> {
                let reader = thread::current().id();
                with_links_once(|links| {
                    if links.entries.contains_key(&number) {
                        return match found::<Value>(links, number) {
                            Some(_) if has_value => Some(Err(Malformed::Shared)),
                            Some(link) if link.reading.is_some_and(|by| by != reader) => None,
                            Some(_) => Some(Ok(true)),
                            None => Some(Err(Malformed::Shared)),
                        };
                    }
                    if number & ISLAND_LINK != 0 {
                        return Some(Err(Malformed::Shared));
                    }
                    // Another thread wrote the value, and has not read it yet.
                    if !has_value {
                        return None;
                    }
                    let mut link: Link<Value> = Link::default();
                    link.reading = Some(reader);
                    link.reserved = Value::$reserve(input);
                    if let Some(at) = link.reserved {
                        links.addresses.insert(address(at), number);
                    }
                    links.entries.insert(number, Entry(Box::new(link)));
                    Some(Ok(false))
                })
            }

            /// A strong reference the program hands the island: its link, whether it lends it
            /// for the call, the value, the first time it writes the link, and the strong and weak
            /// references it holds once it has handed over this one and those in the value.
            impl<Value: ?Sized + Held + 'static> Decode for Pointer<Value> {
                fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                    let number = u64::decode(input)?;
                    let lent = bool::decode(input)?;
                    let has_value = match u8::decode(input)? {
                        0 => false,
                        1 => true,
                        foreign::FOREIGN => return read_strong(input, lent),
                        _ => return Err(Malformed::Shared),
                    };
                    let held = if is_read::<Value>(number, has_value, input)? {
                        let _counted: (u64, u64) = Decode::decode(input)?;
                        with_links(|links| {
                            found::<Value>(links, number)
                                .ok_or(Malformed::Shared)?
                                .taken()
                        })?
                    } else {
                        let held = read_first::<Value>(input, number)?;
                        let counts = Decode::decode(input)?;
                        with_links(|links| begin(links, number, &held, counts))?;
                        held
                    };
                    if lent {
                        with_links(|links| {
                            let link = found::<Value>(links, number).ok_or(Malformed::Shared)?;
                            link.loans = link.loans.saturating_add(1);
                            link.lent = Some(Pointer::as_ptr(&held));
                            Ok(())
                        })?;
                    }
                    Ok(held)
                }

                /// One a cell holds a reference to is the program's, held for it again at once:
                /// the reference borrows one that counts nothing.
                fn borrowed(input: &mut Input<'_>) -> Result<Option<*const Self>, Malformed> {
                    let held = Self::decode(input)?;
                    let at = Pointer::as_ptr(&held);
                    held.forget();
                    Ok(Some(
                        aliased::<Self>(
                            address(at),
                            |found: &Self| {
                                crate::__rydshift_extern_core::ptr::eq(Pointer::as_ptr(found), at)
                            },
                            // SAFETY: the program holds a strong reference to the allocation for as
                            // long as the borrow lasts, and the one made is never dropped.
                            || unsafe { Pointer::from_raw(at) },
                        )
                        .cast_const(),
                    ))
                }
            }

            /// Behind a borrow it is the reference the program lent, which holds no borrow.
            impl<'held, Value: ?Sized + Held + 'static> Lent<'held> for Pointer<Value> {
                fn lend(
                    input: &mut Input<'_>,
                    _held: &'held lend::Held,
                ) -> Result<Self, Malformed> {
                    Self::decode(input)
                }
            }

            /// A strong reference the island gives the program: its link, then the value.
            impl<Value: ?Sized + Held + 'static> Give for Pointer<Value> {
                fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    let at = Pointer::as_ptr(&self);
                    let keeps = Keeps::now();
                    let number = with_links(|links| {
                        let number = linked::<Value>(links, address(at));
                        if let Some(link) = found::<Value>(links, number) {
                            link.strong.push(self);
                            link.keeps.merge(keeps);
                        }
                        number
                    });
                    number.encode(output)?;
                    // SAFETY: the program holds the reference just given, and lets go of it only
                    // once it has read the value.
                    showing(|| unsafe { &*at }.write(output))
                }
            }

            /// A strong reference of its own handed to the program, as `Give` hands one, the
            /// island keeping the one it writes: what the island writes this way it then drops,
            /// as a program's method it moves a value to is handed one. Behind a shared
            /// reference it is shown: its link and the value, the program holding none of it.
            impl<Value: ?Sized + Held + 'static> Encode for Pointer<Value> {
                fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    if !is_showing() {
                        return Pointer::clone(self).give(output);
                    }
                    let number = with_links(|links| {
                        let number = linked::<Value>(links, address(Pointer::as_ptr(self)));
                        if let Some(link) = found::<Value>(links, number) {
                            link.shown = Some(Pointer::as_ptr(self));
                        }
                        number
                    });
                    number.encode(output)?;
                    // The value's own, which the reference has a method of the same name beside.
                    Value::write(self, output)
                }
            }

            /// The program's strong reference, which it lent the island for a call, is held for
            /// it again once the call is over.
            impl<Value: ?Sized + Held + 'static> Forget for Pointer<Value> {
                fn forget(self) {
                    let at = address(Pointer::as_ptr(&self));
                    if forgotten(at, super::foreign::Counted::Strong) {
                        // Counted by the reference the other island holds for the program.
                        return crate::__rydshift_extern_core::mem::forget(self);
                    }
                    let own = with_links(|links| {
                        let number = links.addresses.get(&at).copied();
                        let link = number.and_then(|number| found::<Value>(links, number));
                        let Some(link) = link else {
                            return Some((self, false));
                        };
                        // A reference lent again is the island's, made of the one lent first.
                        if link.relent > 0 {
                            link.relent = link.relent.saturating_sub(1);
                            return Some((self, true));
                        }
                        link.loans = link.loans.saturating_sub(1);
                        if link.loans == 0 {
                            link.lent = None;
                        }
                        link.strong.push(self);
                        None
                    });
                    match own {
                        Some((held, true)) => drop(held),
                        // Nothing is written of a value forgotten, so nothing is too long.
                        Some((held, false)) => {
                            let _is_last = Value::$let_go(held, Parted::Forgotten);
                        }
                        None => {}
                    }
                }

                /// The program makes references of this one while its own copy of what holds it
                /// counts none.
                fn walk(&self, _walker: &mut Walker) {
                    let at = Pointer::as_ptr(self);
                    with_links(|links| {
                        let number = linked::<Value>(links, address(at));
                        if let Some(link) = found::<Value>(links, number) {
                            link.shown = Some(at);
                        }
                    });
                }
            }
        }
    };
}

shared!(sync, Arc, reserve_arc, fill_arc, arc, let_go_arc);
shared!(rc, Rc, reserve_rc, fill_rc, rc, let_go_rc);
