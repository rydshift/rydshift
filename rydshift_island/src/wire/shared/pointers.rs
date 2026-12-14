//! The shared allocations of `Arc` and of `Rc`: what the island holds of each for the program,
//! and how a strong reference crosses, handed over, given or shown.

use super::super::forget::Forget;
use super::super::held::Held;
use super::super::lend::{self, Lent};
use super::super::{Decode, Encode, Give, Input, Malformed, TooLong};
use super::{Change, Entry, ISLAND_LINK, Linked, Links, is_showing, with_links};

macro_rules! shared {
    ($module:ident, $pointer:ident, $new:ident, $let_go:ident) => {
        mod $module {
            use crate::__rydshift_extern_std::$module::{Weak, $pointer as Pointer};
            use crate::__rydshift_extern_std::{boxed::Box, vec, vec::Vec};

            use super::Forget;
            use super::{Change, Entry, Held, Linked, Links, with_links};
            use super::{Decode, Encode, Give, Input, Lent, Malformed, TooLong, lend};

            /// Where the value of `held` is, which names its allocation while it is held.
            fn address<Value: ?Sized>(held: &Pointer<Value>) -> usize {
                Pointer::as_ptr(held).cast::<u8>().addr()
            }

            /// The references the island holds for the program, and where the value lent to the
            /// calls running is, while any runs: a reference the program lent is the island's
            /// for the call, so where the program holds no other, the lent value reaches the
            /// allocation.
            pub(super) struct Link<Value: ?Sized> {
                strong: Vec<Pointer<Value>>,
                weak: Vec<Weak<Value>>,
                loans: usize,
                lent: Option<*const Value>,
                /// References lent again while the program held none but the one it lent, each
                /// a reference the island made of the lent value, which it lets go of after.
                relent: usize,
                /// Where the value the island last showed the program by reference is: what the
                /// program makes a reference of while it holds none and none is lent.
                shown: Option<*const Value>,
            }

            impl<Value: ?Sized> Link<Value> {
                fn new(strong: Vec<Pointer<Value>>) -> Self {
                    Link {
                        strong,
                        weak: Vec::new(),
                        loans: 0,
                        lent: None,
                        relent: 0,
                        shown: None,
                    }
                }

                /// Holds `strong` and `weak` references for the program, as it first hands one
                /// over.
                fn held(&mut self, strong: usize, weak: usize) {
                    if let Some(anchor) = self.anchored() {
                        self.weak.resize_with(weak, || Pointer::downgrade(&anchor));
                        self.strong.resize_with(strong, || Pointer::clone(&anchor));
                    }
                }

                /// A strong reference to the allocation, of one held for the program, of the
                /// value lent to a call running, of a weak one held for the program while the
                /// value lives, or, where the program holds none of these, of the value the
                /// island shows it: the program then asks through that reference, so it lives.
                fn anchored(&self) -> Option<Pointer<Value>> {
                    if let Some(first) = self.strong.first() {
                        return Some(Pointer::clone(first));
                    }
                    if let Some(at) = self.lent.filter(|_| self.loans > 0) {
                        // SAFETY: `at` is where the value of a strong reference lent to a call
                        // that is still running is, which holds the allocation; the count is
                        // raised for the reference made.
                        return Some(unsafe {
                            Pointer::increment_strong_count(at);
                            Pointer::from_raw(at)
                        });
                    }
                    if let Some(first) = self.weak.first() {
                        return first.upgrade();
                    }
                    let at = self.shown?;
                    // SAFETY: the program holds no reference to the allocation and none is lent,
                    // so it asks through a reference the island shows it, which borrows what the
                    // island holds of the allocation for as long as it is used: `at` is that
                    // allocation's value, live; the count is raised for the reference made.
                    Some(unsafe {
                        Pointer::increment_strong_count(at);
                        Pointer::from_raw(at)
                    })
                }
            }

            impl<Value: ?Sized + Held + 'static> Link<Value> {
                /// The strong reference the program hands the island, one of its phantoms, with
                /// the value the program read in place of the island's where the island holds
                /// none.
                fn taken(&mut self, read: Value::Read) -> Result<Pointer<Value>, Malformed> {
                    let Some(mut handed) = self.strong.pop() else {
                        // The program lends again the one reference it holds, lent already.
                        let Some(relent) = self.anchored() else {
                            Value::discard(read);
                            return Err(Malformed::Shared);
                        };
                        Value::discard(read);
                        self.relent = self.relent.saturating_add(1);
                        return Ok(relent);
                    };
                    let (strong, weak) =
                        (Pointer::strong_count(&handed), Pointer::weak_count(&handed));
                    // The island holds a reference of its own, so its copy is the value as it is.
                    if strong != self.strong.len().saturating_add(1) || weak != self.weak.len() {
                        Value::discard(read);
                        return Ok(handed);
                    }
                    // Every reference is the program's: what it hands over is the value as it is.
                    let (phantoms, weak) = (self.strong.len(), self.weak.len());
                    self.strong.clear();
                    self.weak.clear();
                    let replaced = match Pointer::get_mut(&mut handed) {
                        Some(place) => Value::replace(place, read),
                        None => {
                            Value::discard(read);
                            Err(Malformed::Shared)
                        }
                    };
                    self.weak.resize_with(weak, || Pointer::downgrade(&handed));
                    self.strong
                        .resize_with(phantoms, || Pointer::clone(&handed));
                    replaced.map(|()| handed)
                }
            }

            impl<Value: ?Sized + Held + 'static> Linked for Link<Value> {
                fn as_any(&mut self) -> &mut dyn std::any::Any {
                    self
                }

                fn change(&mut self, change: Change) -> Result<bool, Malformed> {
                    match change {
                        Change::RetainStrong => {
                            let anchor = self.anchored().ok_or(Malformed::Shared)?;
                            self.strong.push(anchor);
                        }
                        Change::ReleaseStrong => {
                            let released = self.strong.pop().ok_or(Malformed::Shared)?;
                            return Ok(Value::$let_go(released));
                        }
                        // A weak reference is made of another where the program holds one, whether
                        // or not the value still lives.
                        Change::RetainWeak => match self.weak.first() {
                            Some(first) => {
                                let made = Weak::clone(first);
                                self.weak.push(made);
                            }
                            None => {
                                let anchor = self.anchored().ok_or(Malformed::Shared)?;
                                self.weak.push(Pointer::downgrade(&anchor));
                            }
                        },
                        Change::ReleaseWeak => {
                            self.weak.pop().ok_or(Malformed::Shared)?;
                        }
                    }
                    Ok(false)
                }

                fn counts(&self) -> (usize, usize) {
                    if let Some(anchor) = self.anchored() {
                        // Less the reference just made.
                        return (
                            Pointer::strong_count(&anchor).saturating_sub(1),
                            Pointer::weak_count(&anchor),
                        );
                    }
                    self.weak
                        .first()
                        .map_or((0, 0), |first| (first.strong_count(), first.weak_count()))
                }

                fn upgrade(&mut self) -> bool {
                    let Some(upgraded) = self.weak.first().and_then(Weak::upgrade) else {
                        return false;
                    };
                    self.strong.push(upgraded);
                    true
                }
            }

            /// A strong reference the program hands the island: its link, whether it lends it
            /// for the call, the strong and weak references it holds once it has handed this one
            /// over, and the value as it has it.
            impl<Value: ?Sized + Held + 'static> Decode for Pointer<Value> {
                fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                    let link = u64::decode(input)?;
                    let lent = bool::decode(input)?;
                    let strong = u64::decode(input)?;
                    let weak = u64::decode(input)?;
                    let read = Value::read(input)?;
                    with_links(|links: &mut Links| {
                        let held = match links.entries.get_mut(&link) {
                            Some(entry) => {
                                let Some(found) = entry.0.as_any().downcast_mut::<Link<Value>>()
                                else {
                                    Value::discard(read);
                                    return Err(Malformed::Shared);
                                };
                                let held = found.taken(read)?;
                                if lent {
                                    found.loans = found.loans.saturating_add(1);
                                    found.lent = Some(Pointer::as_ptr(&held));
                                }
                                held
                            }
                            None if link & super::ISLAND_LINK == 0 => {
                                let pending = links.pending.remove(&link).unwrap_or_default();
                                let (strong, weak) = match pending.held(strong, weak) {
                                    Ok(held) => held,
                                    Err(malformed) => {
                                        Value::discard(read);
                                        return Err(malformed);
                                    }
                                };
                                let held = Value::$new(read);
                                let mut found = Link::new(vec![Pointer::clone(&held)]);
                                found.held(strong, weak);
                                if lent {
                                    found.loans = 1;
                                    found.lent = Some(Pointer::as_ptr(&held));
                                }
                                links.addresses.insert(address(&held), link);
                                links.entries.insert(link, Entry(Box::new(found)));
                                held
                            }
                            None => {
                                Value::discard(read);
                                return Err(Malformed::Shared);
                            }
                        };
                        Ok(held)
                    })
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

            /// The link of the allocation whose value is at `at`, made where it has none.
            fn linked<Value: ?Sized + Held + 'static>(links: &mut Links, at: usize) -> u64 {
                let found = links.addresses.get(&at).copied().filter(|link| {
                    links.entries.get_mut(link).is_some_and(|entry| {
                        entry.0.as_any().downcast_mut::<Link<Value>>().is_some()
                    })
                });
                match found {
                    Some(link) => link,
                    // One of another type was freed where this one is.
                    None => {
                        let link = links.make();
                        let made: Link<Value> = Link::new(Vec::new());
                        if let Some(freed) = links.addresses.insert(at, link) {
                            links.entries.remove(&freed);
                        }
                        links.entries.insert(link, Entry(Box::new(made)));
                        link
                    }
                }
            }

            /// A strong reference the island gives the program: its link, then the value.
            impl<Value: ?Sized + Held + 'static> Give for Pointer<Value> {
                fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    with_links(|links: &mut Links| {
                        let link = linked::<Value>(links, address(&self));
                        let written = link
                            .encode(output)
                            .and_then(|()| Value::write(&self, output));
                        let held = links
                            .entries
                            .get_mut(&link)
                            .and_then(|entry| entry.0.as_any().downcast_mut::<Link<Value>>());
                        match (held, written) {
                            (Some(held), Ok(())) => held.strong.push(self),
                            (_, written) => {
                                Value::$let_go(self);
                                return written;
                            }
                        }
                        Ok(())
                    })
                }
            }

            /// A strong reference of its own handed to the program, as `Give` hands one, the
            /// island keeping the one it writes: what the island writes this way it then drops,
            /// as a program's method it moves a value to is handed one. Behind a shared
            /// reference it is shown: its link and the value, the program holding none of it.
            impl<Value: ?Sized + Held + 'static> Encode for Pointer<Value> {
                fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                    if !super::is_showing() {
                        return Pointer::clone(self).give(output);
                    }
                    let link = with_links(|links: &mut Links| {
                        let link = linked::<Value>(links, address(self));
                        if let Some(held) = links
                            .entries
                            .get_mut(&link)
                            .and_then(|entry| entry.0.as_any().downcast_mut::<Link<Value>>())
                        {
                            held.shown = Some(Pointer::as_ptr(self));
                        }
                        link
                    });
                    link.encode(output)?;
                    Value::write(self, output)
                }
            }

            /// The program's strong reference, which it lent the island for a call, is held for
            /// it again once the call is over.
            impl<Value: ?Sized + Held + 'static> Forget for Pointer<Value> {
                fn forget(self) {
                    with_links(|links: &mut Links| {
                        let held = links
                            .addresses
                            .get(&address(&self))
                            .copied()
                            .and_then(|link| links.entries.get_mut(&link))
                            .and_then(|entry| entry.0.as_any().downcast_mut::<Link<Value>>());
                        match held {
                            // A reference lent again is the island's, made of the one lent first.
                            Some(held) if held.relent > 0 => {
                                held.relent = held.relent.saturating_sub(1);
                                drop(self);
                            }
                            Some(held) => {
                                held.loans = held.loans.saturating_sub(1);
                                if held.loans == 0 {
                                    held.lent = None;
                                }
                                held.strong.push(self);
                            }
                            None => {
                                Value::$let_go(self);
                            }
                        }
                    });
                }
            }
        }
    };
}

shared!(sync, Arc, arc, let_go_arc);
shared!(rc, Rc, rc, let_go_rc);
