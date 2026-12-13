//! The elements of a vector lent by generic code that borrows it, in collections and iterators.

use std::collections::{BTreeMap, VecDeque};

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn reversed<Value>(values: &mut Vec<Value>) -> VecDeque<&mut Value> {
    values.iter_mut().rev().collect()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn keyed<Value>(values: &mut Vec<Value>) -> BTreeMap<usize, &mut Value> {
    values.iter_mut().enumerate().collect()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn each<Value>(values: &mut Vec<Value>) -> std::slice::IterMut<'_, Value> {
    values.iter_mut()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn skipping<Value>(values: &mut Vec<Value>) -> impl Iterator<Item = &mut Value> {
    values.iter_mut().skip(1)
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn counted<Value>(values: &mut Vec<Value>) -> impl Iterator<Item = (usize, &mut Value)> {
    values.iter_mut().enumerate()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn paired<'a, Value>(
    values: &'a mut Vec<Value>,
    others: &'a mut Vec<Value>,
) -> impl Iterator<Item = (&'a mut Value, &'a mut Value)> {
    values.iter_mut().zip(others.iter_mut())
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn chained<'a, Value>(
    values: &'a mut Vec<Value>,
    others: &'a mut Vec<Value>,
) -> impl Iterator<Item = &'a mut Value> {
    values
        .iter_mut()
        .chain(others.iter_mut())
        .step_by(2)
        .take(3)
        .peekable()
        .fuse()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn boxed<'a, Value>(
    values: &'a mut Vec<Value>,
) -> Box<dyn Iterator<Item = &'a mut Value> + 'a> {
    Box::new(values.iter_mut())
}

pub(super) fn stepped<'a, Value: 'a>(
    values: impl Iterator<Item = &'a mut Value>,
    change: impl Fn(&mut Value),
) -> usize {
    let mut count = 0;
    for value in values {
        change(value);
        count += 1;
    }
    count
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
pub(super) fn lent<Value>(values: &mut Vec<Value>, read: impl Fn(&mut Vec<&mut Value>)) -> usize {
    let mut held: Vec<&mut Value> = values.iter_mut().collect();
    read(&mut held);
    held.len()
}
