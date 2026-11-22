//! A type of the program's that implements the function traits handed to generic code whose other
//! bounds name its type inside another: a trait of the crate's that gives it in a vector, a tuple,
//! a result and a box, gathers one from a vector, grows a vector of them, swaps one into an option
//! it is lent, and names a vector of it as an associated type; an operator whose right-hand side
//! and output hold it; comparisons with another type and with an option of it; conversions from
//! and into vectors of it; an iterator of its own type that writes members of its own; an iterator
//! of tuples of it; and what makes an iterator of values of its type.

use std::ops::Add;

/// What adds its step.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub by: u32,
}

impl FnOnce<(u32,)> for Step {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        Fn::call(&self, arguments)
    }
}

impl FnMut<(u32,)> for Step {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        Fn::call(&*self, arguments)
    }
}

impl Fn<(u32,)> for Step {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.by)
    }
}

/// What gives, gathers and changes values of its type inside others.
pub trait Grouped: Sized {
    fn split(&self) -> Vec<Self>;
    fn paired(&self) -> (Self, u32);
    fn checked(&self, limit: u32) -> Result<Self, Self>;
    fn boxed(&self) -> Box<Self>;
    fn merged(items: Vec<Self>) -> Self;
    fn grow_all(items: &mut Vec<Self>);
    fn swap_in(&mut self, slot: &mut Option<Self>);
}

impl Grouped for Step {
    fn split(&self) -> Vec<Step> {
        vec![Step { by: self.by }, Step { by: 1 }]
    }

    fn paired(&self) -> (Step, u32) {
        (
            Step {
                by: self.by.saturating_add(1),
            },
            self.by,
        )
    }

    fn checked(&self, limit: u32) -> Result<Step, Step> {
        if self.by <= limit {
            Ok(self.clone())
        } else {
            Err(Step { by: limit })
        }
    }

    fn boxed(&self) -> Box<Step> {
        Box::new(Step {
            by: self.by.saturating_mul(3),
        })
    }

    fn merged(items: Vec<Step>) -> Step {
        Step {
            by: items
                .iter()
                .fold(0, |total: u32, item| total.saturating_add(item.by)),
        }
    }

    fn grow_all(items: &mut Vec<Step>) {
        for item in items.iter_mut() {
            item.by = item.by.saturating_add(100);
        }
        items.push(Step { by: 7 });
    }

    fn swap_in(&mut self, slot: &mut Option<Step>) {
        let old = std::mem::replace(self, slot.take().unwrap_or(Step { by: 0 }));
        *slot = Some(old);
    }
}

fn grouped<F: Fn(u32) -> u32 + Grouped>(function: F) -> Vec<u32> {
    let mut seen: Vec<u32> = function.split().iter().map(|part| part(1)).collect();
    let (paired, count) = function.paired();
    seen.push(paired(count));
    seen.push(match function.checked(5) {
        Ok(kept) => kept(0),
        Err(limited) => limited(1000),
    });
    seen.push(function.boxed()(0));
    let mut many = function.split();
    F::grow_all(&mut many);
    seen.extend(many.iter().map(|item| item(0)));
    seen.push(F::merged(many)(0));
    let mut slot = None;
    let mut held = function;
    held.swap_in(&mut slot);
    seen.push(held(0));
    seen.push(slot.map_or(0, |taken| taken(0)));
    seen
}

/// What names a vector of its type, and totals one.
pub trait Bundle {
    type Many;
    fn many(&self) -> Self::Many;
    fn total(many: &Self::Many) -> u32;
}

impl Bundle for Step {
    type Many = Vec<Step>;

    fn many(&self) -> Vec<Step> {
        vec![
            self.clone(),
            Step {
                by: self.by.saturating_add(1),
            },
        ]
    }

    fn total(many: &Vec<Step>) -> u32 {
        many.iter()
            .fold(0, |total: u32, step| total.saturating_add(step.by))
    }
}

fn bundled<F: Fn(u32) -> u32 + Bundle>(function: &F) -> u32 {
    F::total(&function.many())
}

impl Add<Vec<Step>> for Step {
    type Output = Option<Step>;

    fn add(self, more: Vec<Step>) -> Option<Step> {
        (!more.is_empty()).then(|| Step {
            by: more
                .iter()
                .fold(self.by, |total, step| total.saturating_add(step.by)),
        })
    }
}

fn added<F: Fn(u32) -> u32 + Add<Vec<F>, Output = Option<F>>>(
    function: F,
    more: Vec<F>,
) -> Option<u32> {
    (function + more).map(|sum| sum(0))
}

impl PartialEq<u32> for Step {
    fn eq(&self, other: &u32) -> bool {
        self.by == *other
    }
}

impl PartialOrd<u32> for Step {
    fn partial_cmp(&self, other: &u32) -> Option<std::cmp::Ordering> {
        self.by.partial_cmp(other)
    }
}

impl PartialEq<Option<Step>> for Step {
    fn eq(&self, other: &Option<Step>) -> bool {
        other.as_ref().is_some_and(|step| step.by == self.by)
    }
}

fn compared<F: Fn(u32) -> u32 + PartialEq<u32> + PartialOrd<u32> + PartialEq<Option<F>>>(
    function: &F,
    other: Option<F>,
) -> (bool, bool, bool) {
    (*function == 4, *function < 10, *function == other)
}

impl From<Vec<Step>> for Step {
    fn from(steps: Vec<Step>) -> Step {
        Step {
            by: steps.len().try_into().unwrap_or(u32::MAX),
        }
    }
}

#[expect(
    clippy::from_over_into,
    reason = "the fixture converts into a vector of its type through `Into` itself"
)]
impl Into<Vec<Step>> for Step {
    fn into(self) -> Vec<Step> {
        vec![
            Step { by: self.by },
            Step {
                by: self.by.saturating_mul(2),
            },
        ]
    }
}

fn converted<F: Fn(u32) -> u32 + From<Vec<F>> + Into<Vec<F>>>(function: F) -> (u32, Vec<u32>) {
    let many: Vec<F> = function.into();
    let counts = many.iter().map(|item| item(0)).collect();
    (F::from(many)(0), counts)
}

/// What adds its place, and hops to the next, writing its own `nth` and `count`.
#[derive(Debug)]
pub struct Hop {
    pub at: u32,
}

impl FnOnce<(u32,)> for Hop {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        Fn::call(&self, arguments)
    }
}

impl FnMut<(u32,)> for Hop {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        Fn::call(&*self, arguments)
    }
}

impl Fn<(u32,)> for Hop {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.at)
    }
}

impl Iterator for Hop {
    type Item = Hop;

    fn next(&mut self) -> Option<Hop> {
        (self.at < 5).then(|| {
            self.at = self.at.saturating_add(1);
            Hop { at: self.at }
        })
    }

    fn nth(&mut self, skipped: usize) -> Option<Hop> {
        println!("nth {skipped}");
        self.at = self
            .at
            .saturating_add(skipped.try_into().unwrap_or(u32::MAX));
        self.next()
    }

    fn count(self) -> usize {
        println!("count from {}", self.at);
        2
    }
}

fn hopped<F: Fn(u32) -> u32 + Iterator<Item = F>>(mut function: F) -> (Option<u32>, usize) {
    let reached = function.nth(1).map(|hop| hop(10));
    (reached, function.count())
}

/// What adds ten for each left, and steps to pairs of one with fewer left and the count.
#[derive(Debug)]
pub struct Pairing {
    pub left: u32,
}

impl FnOnce<(u32,)> for Pairing {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        Fn::call(&self, arguments)
    }
}

impl FnMut<(u32,)> for Pairing {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        Fn::call(&*self, arguments)
    }
}

impl Fn<(u32,)> for Pairing {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.left.saturating_mul(10))
    }
}

impl Iterator for Pairing {
    type Item = (Pairing, u32);

    fn next(&mut self) -> Option<(Pairing, u32)> {
        (self.left > 0).then(|| {
            self.left = self.left.saturating_sub(1);
            (Pairing { left: self.left }, self.left)
        })
    }
}

fn paired_items<F: Fn(u32) -> u32 + Iterator<Item = (F, u32)>>(function: F) -> Vec<u32> {
    function.map(|(made, left)| made(left)).collect()
}

/// What adds its step, and makes an iterator of itself and one of ten more.
#[derive(Debug, Clone)]
pub struct Spread {
    pub by: u32,
}

impl FnOnce<(u32,)> for Spread {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        Fn::call(&self, arguments)
    }
}

impl FnMut<(u32,)> for Spread {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        Fn::call(&*self, arguments)
    }
}

impl Fn<(u32,)> for Spread {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.by)
    }
}

impl IntoIterator for Spread {
    type Item = Spread;
    type IntoIter = std::vec::IntoIter<Spread>;

    fn into_iter(self) -> std::vec::IntoIter<Spread> {
        vec![
            Spread { by: self.by },
            Spread {
                by: self.by.saturating_add(10),
            },
        ]
        .into_iter()
    }
}

fn spread<F: Fn(u32) -> u32 + IntoIterator<Item = F>>(function: F) -> Vec<u32> {
    function.into_iter().map(|part| part(1)).collect()
}

pub fn nested_in_other_types() {
    println!("{:?}", grouped(Step { by: 9 }));
    println!("{}", bundled(&Step { by: 3 }));
    println!(
        "{:?} {:?}",
        added(Step { by: 1 }, vec![Step { by: 2 }, Step { by: 3 }]),
        added(Step { by: 1 }, Vec::new())
    );
    println!("{:?}", compared(&Step { by: 4 }, Some(Step { by: 4 })));
    println!("{:?}", converted(Step { by: 5 }));
    println!("{:?}", hopped(Hop { at: 0 }));
    println!("{:?}", paired_items(Pairing { left: 3 }));
    println!("{:?}", spread(Spread { by: 2 }));
}
