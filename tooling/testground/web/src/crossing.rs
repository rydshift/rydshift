//! Iterators part way along, the functions they call, and closures, sent to a worker: each
//! message a copy that goes on where the original would have, calling the same functions, and a
//! closure that holds a copy of what it captured, one made in generic code among them.

use std::cell::LazyCell;
use std::collections::BTreeSet;
use std::path::Path;

use rydshift::web::worker::{Worker, WorkerScope};

use fixtures_dependency_base::values::{offsetting, squaring};

use crate::page::{Page, PageError, show};

fn tripled(value: u32) -> u32 {
    value.saturating_mul(3)
}

fn next_power(value: &u32) -> Option<u32> {
    value.checked_mul(2).filter(|power| *power < 100)
}

fn greeting() -> String {
    String::from("made lazily")
}

/// What generic code makes a value of, at whatever type it is chosen.
fn doubled<T: Copy + std::ops::Add<Output = T>>(value: T) -> T {
    value + value
}

/// A function generic code makes a value of, of the type it is chosen at.
fn doubling<T: Copy + std::ops::Add<Output = T>>() -> fn(T) -> T {
    doubled::<T>
}

/// A closure made in generic code, which multiplies by what it captured.
fn scaling<T: Into<u32> + Copy + 'static>(factor: T) -> impl Fn(u32) -> u32 + 'static {
    move |value| value.saturating_mul(factor.into())
}

/// What the page sends: iterators that call functions of the crate's and a closure, text and a
/// path stepped part way, a set operation, a constructor made a function, a lazy cell, a slice's
/// exact chunks, text split by a closure and a closure made in generic code.
pub struct Crossing<F, P: FnMut(char) -> bool, S, O> {
    pub mapped: std::iter::Map<std::vec::IntoIter<u32>, fn(u32) -> u32>,
    pub filtered: std::iter::Filter<std::vec::IntoIter<u32>, F>,
    pub powers: std::iter::Successors<u32, fn(&u32) -> Option<u32>>,
    pub escaped: std::str::EscapeDefault<'static>,
    pub components: std::path::Components<'static>,
    pub difference: std::collections::btree_set::Difference<'static, u32>,
    pub wrap: fn(u32) -> Option<u32>,
    pub lazy: LazyCell<String, fn() -> String>,
    pub chunks: std::slice::ChunksExact<'static, u32>,
    pub words: std::str::Split<'static, P>,
    pub scaled: S,
    pub doubling: fn(u32) -> u32,
    pub offset: O,
    pub squaring: fn(u32) -> u32,
}

/// The message the page sends, each iterator part way along.
#[expect(
    clippy::type_complexity,
    reason = "the message is of each iterator's own closures, as the type the worker is spawned at"
)]
pub fn sent(
    threshold: u32,
) -> Crossing<
    impl FnMut(&u32) -> bool + 'static,
    impl FnMut(char) -> bool + 'static,
    impl Fn(u32) -> u32 + 'static,
    impl Fn(u32) -> u32 + 'static,
> {
    let mut mapped = vec![1_u32, 2, 3, 4]
        .into_iter()
        .map(tripled as fn(u32) -> u32);
    let _ = mapped.next();
    let filtered = vec![5_u32, 10, 15, 20]
        .into_iter()
        .filter(move |value| *value > threshold);
    let mut powers = std::iter::successors(Some(1_u32), next_power as fn(&u32) -> Option<u32>);
    let _ = powers.next();
    let mut escaped = "a\tb\"c".escape_default();
    let _ = escaped.next();
    let mut components = Path::new("/srv/data/archive.tar").components();
    let _ = components.next();
    let first: &'static BTreeSet<u32> = Box::leak(Box::new(BTreeSet::from([1, 2, 3, 4, 5])));
    let second: &'static BTreeSet<u32> = Box::leak(Box::new(BTreeSet::from([2, 4])));
    let mut difference = first.difference(second);
    let _ = difference.next();
    let values: &'static [u32] = Box::leak(Box::new([1, 2, 3, 4, 5, 6, 7]));
    #[expect(
        clippy::chunks_exact_to_as_chunks,
        reason = "a `ChunksExact` part way along is what crosses"
    )]
    let mut chunks = values.chunks_exact(2);
    let _ = chunks.next();
    let separator = ',';
    #[expect(
        clippy::manual_pattern_char_comparison,
        reason = "a `Split` whose pattern is a closure holding what it captured is what crosses"
    )]
    let mut words =
        "alpha,beta;gamma,delta".split(move |character| character == separator || character == ';');
    let _ = words.next();
    Crossing {
        mapped,
        filtered,
        powers,
        escaped,
        components,
        difference,
        wrap: Some,
        lazy: LazyCell::new(greeting),
        chunks,
        words,
        scaled: scaling(3_u8),
        doubling: doubling::<u32>(),
        offset: offsetting(5_u8),
        squaring: squaring::<u32>(),
    }
}

/// What the worker makes of what it is sent, as the page shows it.
pub fn summary<F, P, S, O>(crossing: Crossing<F, P, S, O>) -> String
where
    F: FnMut(&u32) -> bool + 'static,
    P: FnMut(char) -> bool + 'static,
    S: Fn(u32) -> u32 + 'static,
    O: Fn(u32) -> u32 + 'static,
{
    let mapped: Vec<u32> = crossing.mapped.collect();
    let filtered: Vec<u32> = crossing.filtered.collect();
    let powers: Vec<u32> = crossing.powers.collect();
    let escaped: String = crossing.escaped.collect();
    let components: Vec<String> = crossing
        .components
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    let difference: Vec<u32> = crossing.difference.copied().collect();
    let remainder = crossing.chunks.remainder().to_vec();
    let chunks: Vec<Vec<u32>> = crossing.chunks.map(<[u32]>::to_vec).collect();
    let words: Vec<&str> = crossing.words.collect();
    format!(
        "mapped {mapped:?}; filtered {filtered:?}; powers {powers:?}; escaped {escaped}; components {}; difference {difference:?}; wrapped {:?}; lazy {}; chunks {chunks:?} {remainder:?}; words {words:?}; scaled {}; doubled {} {}; offset {}; squared {}",
        components.join("|"),
        (crossing.wrap)(7),
        *crossing.lazy,
        (crossing.scaled)(14),
        (crossing.doubling)(21),
        std::ptr::fn_addr_eq(crossing.doubling, doubling::<u32>()),
        (crossing.offset)(10),
        (crossing.squaring)(9),
    )
}

/// Runs in the worker: answers each message with what it makes of it.
pub fn answer_crossing<F, P, S, O>(scope: WorkerScope<Crossing<F, P, S, O>, String>)
where
    F: FnMut(&u32) -> bool + 'static,
    P: FnMut(char) -> bool + 'static,
    S: Fn(u32) -> u32 + 'static,
    O: Fn(u32) -> u32 + 'static,
{
    let replying = scope.clone();
    scope
        .on_message(move |crossing| replying.post(&summary(crossing)))
        .forget();
}

/// Spawns the worker for messages of the type of `_probe`, whose closures name it.
#[expect(
    clippy::type_complexity,
    reason = "the worker is spawned at the message's own type, of each of its closures"
)]
fn spawned_for<F, P, S, O>(
    page: &Page,
    _probe: &Crossing<F, P, S, O>,
) -> Result<Worker<Crossing<F, P, S, O>, String>, rydshift::web::Error>
where
    F: FnMut(&u32) -> bool + 'static,
    P: FnMut(char) -> bool + 'static,
    S: Fn(u32) -> u32 + 'static,
    O: Fn(u32) -> u32 + 'static,
{
    Ok(Worker::spawn(page.scope(), answer_crossing::<F, P, S, O>)?)
}

pub fn wire(page: &Page) -> Result<(), PageError> {
    let result = page.element("crossing-result")?;
    let probe = sent(9);
    let worker = match spawned_for(page, &probe) {
        Ok(worker) => worker,
        Err(error) => {
            show(&result, &format!("Crossing: {error}"));
            return Ok(());
        }
    };
    drop(probe);
    let answered = result.clone();
    worker
        .on_message(move |text| show(&answered, &text))
        .forget();
    page.on_click("crossing-send", move || {
        show(&result, "Crossing: sending");
        worker.post(&sent(9));
    })
}

#[cfg(test)]
mod tests {
    use super::{sent, summary};

    #[test]
    fn what_the_worker_answers() {
        assert_eq!(
            summary(sent(9)),
            "mapped [6, 9, 12]; filtered [10, 15, 20]; powers [2, 4, 8, 16, 32, 64]; escaped \\tb\\\"c; components srv|data|archive.tar; difference [3, 5]; wrapped Some(7); lazy made lazily; chunks [[3, 4], [5, 6]] [7]; words [\"beta\", \"gamma\", \"delta\"]; scaled 42; doubled 42 true; offset 15; squared 81"
        );
    }
}
