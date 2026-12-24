//! What the island holds of each shared allocation for the program, of `Arc`'s and of `Rc`'s.

use super::super::held::Held;
use super::super::homes::Home;
use super::super::located::Target;
use super::{Change, Input, Keeps, Linked, Malformed, Released, Writing, foreign};

macro_rules! link {
    ($module:ident, $pointer:ident, $let_go:ident) => {
        pub(super) mod $module {
            use crate::__rydshift_extern_core::mem::{self, ManuallyDrop};
            use crate::__rydshift_extern_std::$module::{Weak, $pointer as Pointer};
            use crate::__rydshift_extern_std::{boxed::Box, thread, vec::Vec};

            use super::{
                Change, Held, Home, Input, Keeps, Linked, Malformed, Released, Target, Writing,
                foreign,
            };

            /// The references the island holds for the program, and where the value lent to the
            /// calls running is, while any runs: a reference the program lent is the island's
            /// for the call, so where the program holds no other, the lent value reaches the
            /// allocation.
            pub(in super::super) struct Link<Value: ?Sized> {
                pub strong: Vec<Pointer<Value>>,
                pub weak: Vec<Weak<Value>>,
                pub loans: usize,
                pub lent: Option<*const Value>,
                /// References lent again while the program held none but the one it lent, each
                /// a reference the island made of the lent value, which it lets go of after.
                pub relent: usize,
                /// Where the value the island last showed the program by reference is: what the
                /// program makes a reference of while it holds none and none is lent.
                pub shown: Option<*const Value>,
                /// Where a weak reference lent, or shown last, points, which is one still.
                pub shown_weak: Option<*const Value>,
                /// Weak references lent again, as `relent` counts strong ones.
                pub relent_weak: usize,
                /// The allocation, while its value is being read.
                pub reserved: Option<*const Value>,
                /// The thread that is reading the value.
                pub reading: Option<thread::ThreadId>,
                /// The numbers of the cells in the value.
                pub cells: Vec<u64>,
                /// Where the program holds the values the island keeps that are in the value.
                pub homes: Vec<Home>,
                /// What the value keeps of the calls that gave it, which may borrow their
                /// arguments: kept until the value is dropped.
                pub keeps: Keeps,
            }

            impl<Value: ?Sized> Default for Link<Value> {
                fn default() -> Self {
                    Link {
                        strong: Vec::new(),
                        weak: Vec::new(),
                        loans: 0,
                        lent: None,
                        relent: 0,
                        shown: None,
                        shown_weak: None,
                        relent_weak: 0,
                        reserved: None,
                        reading: None,
                        cells: Vec::new(),
                        homes: Vec::new(),
                        keeps: Keeps::default(),
                    }
                }
            }

            impl<Value: ?Sized> Link<Value> {
                /// Holds `strong` and `weak` references for the program, of `held`, as it first
                /// hands one over.
                pub fn hold(&mut self, held: &Pointer<Value>, strong: usize, weak: usize) {
                    self.weak.resize_with(weak, || Pointer::downgrade(held));
                    self.strong.resize_with(strong, || Pointer::clone(held));
                }

                /// A strong reference to the allocation, of one held for the program, of the
                /// value lent to a call running, of a weak one held for the program while the
                /// value lives, or, where the program holds none of these, of the value the
                /// island shows it: the program then asks through that reference, so it lives.
                pub fn anchored(&self) -> Option<Pointer<Value>> {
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
                    let Some(at) = self.shown else {
                        return self.weakly().and_then(|weak| weak.upgrade());
                    };
                    // SAFETY: the program holds no reference to the allocation and none is lent,
                    // so it asks through a reference the island shows it, which borrows what the
                    // island holds of the allocation for as long as it is used: `at` is that
                    // allocation's value, live; the count is raised for the reference made.
                    Some(unsafe {
                        Pointer::increment_strong_count(at);
                        Pointer::from_raw(at)
                    })
                }

                /// A weak reference to the allocation, whether or not its value lives: of one held
                /// for the program, of the allocation whose value is being read, or of one lent
                /// or shown.
                pub fn weakly(&self) -> Option<Weak<Value>> {
                    if let Some(first) = self.weak.first() {
                        return Some(Weak::clone(first));
                    }
                    if let Some(at) = self.reserved {
                        // SAFETY: `at` is the allocation of the strong reference its value is
                        // written for, which this borrows and lets go of none.
                        let reserved = ManuallyDrop::new(unsafe { Pointer::from_raw(at) });
                        return Some(Pointer::downgrade(&reserved));
                    }
                    let at = self.shown_weak?;
                    // SAFETY: the program asks through a weak reference the island lent or shows,
                    // which holds the allocation; this borrows it and lets go of none.
                    let shown = ManuallyDrop::new(unsafe { Weak::from_raw(at) });
                    Some(Weak::clone(&shown))
                }
            }

            impl<Value: ?Sized + Held + 'static> Link<Value> {
                /// The strong reference the program hands the island, one of its phantoms, or one
                /// more of the allocation whose value it is in, which is being read.
                pub fn taken(&mut self) -> Result<Pointer<Value>, Malformed> {
                    if let Some(at) = self.reserved {
                        // SAFETY: `at` is the allocation its value is written into before this
                        // reference, inside that value, is reached; its count is raised for it.
                        return Ok(unsafe {
                            Pointer::increment_strong_count(at);
                            Pointer::from_raw(at)
                        });
                    }
                    if let Some(handed) = self.strong.pop() {
                        return Ok(handed);
                    }
                    // The program lends again the one reference it holds, lent already.
                    let relent = self.anchored().ok_or(Malformed::Shared)?;
                    self.relent = self.relent.saturating_add(1);
                    Ok(relent)
                }

                /// A strong reference lent is the island's, or one more made of it was already.
                fn handed(&mut self) {
                    if self.relent > 0 {
                        self.relent = self.relent.saturating_sub(1);
                        return;
                    }
                    self.loans = self.loans.saturating_sub(1);
                    if self.loans == 0 {
                        self.lent = None;
                    }
                }

                /// The weak reference the program hands the island, one of its phantoms.
                pub fn taken_weak(&mut self) -> Result<Weak<Value>, Malformed> {
                    if let Some(handed) = self.weak.pop() {
                        return Ok(handed);
                    }
                    let relent = self.weakly().ok_or(Malformed::Shared)?;
                    if self.reserved.is_none() {
                        self.relent_weak = self.relent_weak.saturating_add(1);
                    }
                    Ok(relent)
                }
            }

            impl<Value: ?Sized + Held + 'static> Linked for Link<Value> {
                fn as_any(&mut self) -> &mut dyn std::any::Any {
                    self
                }

                fn is_reading(&self) -> bool {
                    self.reading.is_some()
                }

                fn change(&mut self, change: Change) -> Result<Option<Released>, Malformed> {
                    match change {
                        Change::RetainStrong => {
                            let anchor = self.anchored().ok_or(Malformed::Shared)?;
                            self.strong.push(anchor);
                        }
                        Change::ReleaseStrong => {
                            let released = self.strong.pop().ok_or(Malformed::Shared)?;
                            return Ok(Some(Box::new(|parted| Value::$let_go(released, parted))));
                        }
                        // A weak reference is made of another where the program holds one, whether
                        // or not the value still lives.
                        Change::RetainWeak => {
                            let made = match self.weak.first() {
                                Some(first) => Some(Weak::clone(first)),
                                None => self
                                    .anchored()
                                    .map(|anchor| Pointer::downgrade(&anchor))
                                    .or_else(|| self.weakly()),
                            };
                            self.weak.push(made.ok_or(Malformed::Shared)?);
                        }
                        Change::ReleaseWeak => {
                            self.weak.pop().ok_or(Malformed::Shared)?;
                        }
                        Change::HandStrong => self.handed(),
                        Change::HandWeak => {
                            self.relent_weak = self.relent_weak.saturating_sub(1);
                        }
                    }
                    Ok(None)
                }

                fn located(&self, target: Target) -> Option<Vec<u32>> {
                    if let Some(first) = self.strong.first() {
                        return first.located(target);
                    }
                    let at = self.lent.filter(|_| self.loans > 0)?;
                    // SAFETY: as in `anchored`, the value lent to a call still running lives.
                    unsafe { &*at }.located(target)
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
                    let Some(upgraded) = self.weakly().and_then(|weak| weak.upgrade()) else {
                        return false;
                    };
                    self.strong.push(upgraded);
                    true
                }

                fn written(&self) -> Option<Writing> {
                    let at = Pointer::as_ptr(self.strong.last()?);
                    // SAFETY: the program holds the reference just made for it, and lets go of it
                    // only once it has read the value.
                    Some(Box::new(move |output| unsafe { &*at }.write(output)))
                }

                fn foreign(
                    &mut self,
                    act: foreign::Act,
                    input: &mut Input<'_>,
                ) -> Result<Vec<u8>, Malformed> {
                    Link::foreign(self, act, input)
                }

                fn emptied(&mut self) -> (Vec<u64>, Keeps) {
                    self.shown = None;
                    self.shown_weak = None;
                    self.homes.clear();
                    (mem::take(&mut self.cells), mem::take(&mut self.keeps))
                }
            }
        }
    };
}

link!(sync, Arc, let_go_arc);
link!(rc, Rc, let_go_rc);
