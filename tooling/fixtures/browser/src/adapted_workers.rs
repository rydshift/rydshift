//! Workers sent what each kind of message copies: adapters that call a function of the crate's or
//! a closure, set operations, escapes of text and bytes, a path's components and ancestors, the
//! paths a variable lists, a lazy cell, the bytes a vectored write lends, and the functions code
//! of no type parameters makes values of.

use std::cell::LazyCell;
use std::collections::{BTreeSet, HashSet};
use std::io::IoSlice;
use std::path::Path;

use rydshift::web::Error;
use rydshift::web::sys::Global;
use rydshift::web::worker::{Worker, WorkerScope};

/// Doubles what it is handed, which a map calls.
fn doubled(value: u32) -> u32 {
    value.saturating_mul(2)
}

/// Whether what it is handed is even, which a filter calls.
fn even(value: &u32) -> bool {
    value % 2 == 0
}

/// What `adapters_through` sends: a map by a function of the crate's, a filter by a closure that
/// captured a value, a scan, a flat map and a chain of two different iterators, each part way.
type Adapted = (
    std::iter::Map<std::vec::IntoIter<u32>, fn(u32) -> u32>,
    std::iter::Filter<std::vec::IntoIter<u32>, fn(&u32) -> bool>,
    std::iter::Take<std::iter::Successors<u32, fn(&u32) -> Option<u32>>>,
);

fn next_power(value: &u32) -> Option<u32> {
    value.checked_mul(2)
}

/// Runs in the worker: answers each with what it has left summed.
fn summed(scope: WorkerScope<Adapted, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(mapped, filtered, powers)| {
            let sum = mapped
                .chain(filtered)
                .chain(powers)
                .fold(0_u32, u32::wrapping_add);
            replying.post(&sum);
        })
        .forget();
}

/// Sends a worker adapters that call functions of the crate's.
pub fn adapters_through(scope: &Global) -> Result<Worker<Adapted, u32>, Error> {
    let worker = Worker::spawn(scope, summed)?;
    let mut mapped = vec![1_u32, 2, 3].into_iter().map(doubled as fn(u32) -> u32);
    let _ = mapped.next();
    let filtered = vec![4_u32, 5, 6]
        .into_iter()
        .filter(even as fn(&u32) -> bool);
    let powers = std::iter::successors(Some(1_u32), next_power as fn(&u32) -> Option<u32>).take(5);
    worker.post(&(mapped, filtered, powers));
    Ok(worker)
}

/// What `sets_through` sends: what is left of a tree's difference and a hash set's union.
type Operated = (
    std::collections::btree_set::Difference<'static, u32>,
    std::collections::hash_set::Union<'static, u32, std::hash::RandomState>,
);

fn counted_sets(scope: WorkerScope<Operated, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(difference, union)| {
            let count = difference.count().saturating_add(union.count());
            replying.post(&u32::try_from(count).unwrap_or(u32::MAX));
        })
        .forget();
}

/// Sends a worker set operations part way along.
pub fn sets_through(scope: &Global) -> Result<Worker<Operated, u32>, Error> {
    let worker = Worker::spawn(scope, counted_sets)?;
    let first: &'static BTreeSet<u32> = Box::leak(Box::new([1, 2, 3, 4].into_iter().collect()));
    let second: &'static BTreeSet<u32> = Box::leak(Box::new([2, 4].into_iter().collect()));
    let mut difference = first.difference(second);
    let _ = difference.next();
    let left: &'static HashSet<u32> = Box::leak(Box::new([5, 6].into_iter().collect()));
    let right: &'static HashSet<u32> = Box::leak(Box::new([6, 7].into_iter().collect()));
    worker.post(&(difference, left.union(right)));
    Ok(worker)
}

/// What `text_through` sends: text's escapes and UTF-16 units, a byte slice's ASCII escape, a
/// path's components and ancestors and the paths a variable lists, each part way.
type Texts = (
    std::str::EscapeDefault<'static>,
    std::str::EncodeUtf16<'static>,
    std::slice::EscapeAscii<'static>,
    std::path::Components<'static>,
    std::path::Ancestors<'static>,
    std::env::SplitPaths<'static>,
);

fn measured_texts(scope: WorkerScope<Texts, u32>) {
    let replying = scope.clone();
    scope
        .on_message(
            move |(escaped, units, ascii, components, ancestors, paths)| {
                let total = escaped
                    .count()
                    .saturating_add(units.count())
                    .saturating_add(ascii.count())
                    .saturating_add(components.count())
                    .saturating_add(ancestors.count())
                    .saturating_add(paths.count());
                replying.post(&u32::try_from(total).unwrap_or(u32::MAX));
            },
        )
        .forget();
}

/// Sends a worker iterators of text, bytes and paths.
pub fn text_through(scope: &Global) -> Result<Worker<Texts, u32>, Error> {
    let worker = Worker::spawn(scope, measured_texts)?;
    let mut escaped = "tab\tquote\"".escape_default();
    let _ = escaped.next();
    let mut units = "é😀".encode_utf16();
    let _ = units.next();
    let ascii = b"\x00ok".escape_ascii();
    let mut components = Path::new("/usr/local/bin").components();
    let _ = components.next();
    let ancestors = Path::new("/a/b/c").ancestors();
    let paths = std::env::split_paths("/one:/two");
    worker.post(&(escaped, units, ascii, components, ancestors, paths));
    Ok(worker)
}

/// What `values_through` sends: a lazy cell made by a function of the crate's, the bytes a
/// vectored write lends, a constructor made a value, and a closure that captured a value.
type Values<F> = (
    LazyCell<u32, fn() -> u32>,
    IoSlice<'static>,
    fn(u32) -> Option<u32>,
    F,
);

fn forty_two() -> u32 {
    42
}

fn applied<F: Fn(u32) -> u32 + 'static>(scope: WorkerScope<Values<F>, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |(lazy, bytes, wrapped, captured)| {
            let made = wrapped(*lazy).unwrap_or(0);
            replying.post(&captured(
                made.saturating_add(u32::try_from(bytes.len()).unwrap_or(0)),
            ));
        })
        .forget();
}

/// Sends a worker a lazy cell, vectored bytes, a constructor and a closure.
pub fn values_through(scope: &Global) -> Result<(), Error> {
    let offset = 7_u32;
    let step = move |value: u32| value.saturating_add(offset);
    let worker = Worker::spawn(scope, applied::<_>)?;
    let lazy: LazyCell<u32, fn() -> u32> = LazyCell::new(forty_two);
    let bytes = IoSlice::new(b"lent");
    worker.post(&(lazy, bytes, Some as fn(u32) -> Option<u32>, step));
    Ok(())
}
