//! A dependency with nothing written into it for an island: no island functions, and no type of
//! it crosses, so a crate that calls it from its island compiles it as cargo asks. Its generic
//! code holds only where traits are proved as stable Rust proves them: a nightly's default
//! solver takes the `Arc` itself for the batch, where stable derefs it, as surrealdb-diskann's
//! index does.

use std::sync::Arc;

/// Elements read one at a time, each borrowing the batch.
#[expect(
    clippy::len_without_is_empty,
    reason = "a trait of as few methods as its crossing takes"
)]
pub trait Batch: Send + Sync + 'static {
    type Element<'a>: Copy;

    fn len(&self) -> usize;

    fn get(&self, index: usize) -> Self::Element<'_>;
}

/// Rows of numbers.
pub struct Rows(pub Vec<u32>);

impl Batch for Rows {
    type Element<'a> = &'a u32;

    fn len(&self) -> usize {
        self.0.len()
    }

    fn get(&self, index: usize) -> &u32 {
        &self.0[index]
    }
}

/// What takes an element of a batch.
pub trait SetElement<T> {
    fn set(&self, value: T) -> u32;
}

/// Takes a row's number as it is.
pub struct Sum;

impl<'a> SetElement<&'a u32> for Sum {
    fn set(&self, value: &'a u32) -> u32 {
        *value
    }
}

/// An index of what its provider takes.
pub struct Index<P>(pub P);

impl<P> Index<P> {
    fn chunk<B>(&self, batch: &B) -> u32
    where
        B: Batch,
        P: for<'a> SetElement<B::Element<'a>>,
    {
        (0..batch.len())
            .map(|index| self.0.set(batch.get(index)))
            .sum()
    }

    /// Sets every element of a shared batch, through a reference to its `Arc` that the call
    /// derefs to the batch.
    pub fn all<B>(&self, batch: &Arc<B>) -> u32
    where
        B: Batch,
        P: for<'a> SetElement<B::Element<'a>>,
    {
        let held = batch.clone();
        self.chunk(&held)
    }
}

/// The total of `values`, set through an index of a shared batch.
pub fn shared_total(values: Vec<u32>) -> u32 {
    Index(Sum).all::<Rows>(&Arc::new(Rows(values)))
}

/// How far into one piece of text another starts, by where each lies, as `nom::Offset` tells.
pub trait Offset {
    fn offset(&self, second: &Self) -> usize;
}

impl Offset for str {
    fn offset(&self, second: &Self) -> usize {
        (second.as_ptr() as usize).wrapping_sub(self.as_ptr() as usize)
    }
}
