//! Iterators part way along, the functions they call, and closures, sent to a worker: each
//! message a copy that goes on where the original would have, calling the same functions, and a
//! closure that holds a copy of what it captured.

use std::cell::LazyCell;
use std::collections::BTreeSet;
use std::path::Path;

use rydshift::web::worker::{Worker, WorkerScope};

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

/// What the page sends: iterators that call functions of the crate's and a closure, text and a
/// path stepped part way, a set operation, a constructor made a function and a lazy cell.
pub struct Crossing<F> {
    pub mapped: std::iter::Map<std::vec::IntoIter<u32>, fn(u32) -> u32>,
    pub filtered: std::iter::Filter<std::vec::IntoIter<u32>, F>,
    pub powers: std::iter::Successors<u32, fn(&u32) -> Option<u32>>,
    pub escaped: std::str::EscapeDefault<'static>,
    pub components: std::path::Components<'static>,
    pub difference: std::collections::btree_set::Difference<'static, u32>,
    pub wrap: fn(u32) -> Option<u32>,
    pub lazy: LazyCell<String, fn() -> String>,
}

/// The message the page sends, each iterator part way along.
pub fn sent(threshold: u32) -> Crossing<impl FnMut(&u32) -> bool + 'static> {
    let mut mapped = vec![1_u32, 2, 3, 4].into_iter().map(tripled as fn(u32) -> u32);
    let _ = mapped.next();
    let filtered = vec![5_u32, 10, 15, 20].into_iter().filter(move |value| *value > threshold);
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
    Crossing {
        mapped,
        filtered,
        powers,
        escaped,
        components,
        difference,
        wrap: Some,
        lazy: LazyCell::new(greeting),
    }
}

/// What the worker makes of what it is sent, as the page shows it.
pub fn summary<F: FnMut(&u32) -> bool + 'static>(crossing: Crossing<F>) -> String {
    let mapped: Vec<u32> = crossing.mapped.collect();
    let filtered: Vec<u32> = crossing.filtered.collect();
    let powers: Vec<u32> = crossing.powers.collect();
    let escaped: String = crossing.escaped.collect();
    let components: Vec<String> = crossing
        .components
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    let difference: Vec<u32> = crossing.difference.copied().collect();
    format!(
        "mapped {mapped:?}; filtered {filtered:?}; powers {powers:?}; escaped {escaped}; components {}; difference {difference:?}; wrapped {:?}; lazy {}",
        components.join("|"),
        (crossing.wrap)(7),
        *crossing.lazy,
    )
}

/// Runs in the worker: answers each message with what it makes of it.
pub fn answer_crossing<F: FnMut(&u32) -> bool + 'static>(scope: WorkerScope<Crossing<F>, String>) {
    let replying = scope.clone();
    scope
        .on_message(move |crossing| replying.post(&summary(crossing)))
        .forget();
}

/// Spawns the worker for messages of the closure `_filter`'s type.
fn spawned_for<F: FnMut(&u32) -> bool + 'static>(
    page: &Page,
    _filter: &Crossing<F>,
) -> Result<Worker<Crossing<F>, String>, rydshift::web::Error> {
    Ok(Worker::spawn(page.scope(), answer_crossing::<F>)?)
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
            "mapped [6, 9, 12]; filtered [10, 15, 20]; powers [2, 4, 8, 16, 32, 64]; escaped \\tb\\\"c; components srv|data|archive.tar; difference [3, 5]; wrapped Some(7); lazy made lazily"
        );
    }
}
