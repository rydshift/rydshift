//! Each site where a standard adapter calls a method of an iterator it holds. The method it calls
//! is `b.` of the second of two iterators, `o.` of the iterator of iterators and `i.` of one it
//! gives.

mod composed;
mod single;

/// A site's field, the adapter and the method of it whose call makes it, the method it calls, and
/// which of that method's distinct call sites in the run it is.
pub(super) type Site = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    usize,
);

/// Every site, by the adapters each group holds.
pub(super) const SITES: &[&[Site]] = &[single::SITES, composed::SITES];
