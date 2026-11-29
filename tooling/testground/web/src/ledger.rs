//! A ledger sent to a worker and back: each message a copy of a value made of the standard
//! library's collections, cells and values, of the crate's own types and of a dependency's, which
//! each side goes on changing as the original would be changed.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::ops::{Bound, RangeInclusive};
use std::time::Duration;

use fixtures_dependency_base::shapes::Shape;
use fixtures_dependency_base::values::Point;
use rydshift::web::worker::{Worker, WorkerScope};

use crate::page::{Page, PageError, show};

/// Where a part is kept: a key the worker's copy of a map goes on hashing and comparing.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shelf {
    pub row: u8,
    pub column: u8,
}

pub struct Ledger {
    pub stock: HashMap<Shelf, Vec<String>>,
    pub sorted: BTreeMap<String, u32>,
    pub queue: VecDeque<u16>,
    pub seen: HashSet<u32>,
    pub heap: BinaryHeap<i64>,
    pub hits: Cell<u32>,
    pub notes: RefCell<String>,
    pub span: RangeInclusive<u32>,
    pub limit: Bound<u8>,
    pub label: Cow<'static, str>,
    pub waited: Duration,
    pub order: Ordering,
    pub corners: BTreeSet<Point>,
    pub shape: Shape,
}

/// The ledger the page sends.
pub fn opened() -> Ledger {
    let mut queue = VecDeque::new();
    queue.push_back(3);
    queue.push_front(1);
    Ledger {
        stock: HashMap::from([
            (Shelf { row: 1, column: 2 }, vec!["bolts".to_string()]),
            (
                Shelf { row: 0, column: 5 },
                vec!["nuts".to_string(), "washers".to_string()],
            ),
        ]),
        sorted: BTreeMap::from([("b".to_string(), 2), ("a".to_string(), 1)]),
        queue,
        seen: HashSet::from([4, 8]),
        heap: BinaryHeap::from([5, 1, 9]),
        hits: Cell::new(2),
        notes: RefCell::new("noted".to_string()),
        span: 1..=3,
        limit: Bound::Excluded(7),
        label: Cow::Borrowed("dock"),
        waited: Duration::from_millis(1500),
        order: Ordering::Less,
        corners: BTreeSet::from([Point { x: 3, y: 1 }, Point { x: -1, y: 2 }]),
        shape: Shape::Square { side: 1.5 },
    }
}

/// What the worker does to the ledger it is sent, through the copy's own collections.
pub fn worked(mut ledger: Ledger) -> Ledger {
    ledger
        .stock
        .entry(Shelf { row: 9, column: 9 })
        .or_default()
        .push("gears".to_string());
    ledger.sorted.insert("c".to_string(), 3);
    ledger.queue.push_front(0);
    let _already = ledger.seen.insert(4);
    ledger.heap.push(10);
    ledger.hits.set(ledger.hits.get().saturating_add(1));
    #[expect(
        clippy::single_char_add_str,
        reason = "the worker changes the copy's text through `push_str`"
    )]
    ledger.notes.borrow_mut().push_str("!");
    for _taken in ledger.span.by_ref() {}
    ledger.label.to_mut().push('s');
    ledger.waited += Duration::from_millis(500);
    ledger.order = ledger.order.reverse();
    ledger.corners.insert(Point { x: -1, y: 0 });
    if let Shape::Square { side } = ledger.shape {
        ledger.shape = Shape::Circle { radius: side };
    }
    ledger
}

/// What the page shows of the ledger the worker sent back.
pub fn summary(ledger: &Ledger) -> String {
    let items: usize = ledger.stock.values().map(Vec::len).sum();
    let keys: Vec<&str> = ledger.sorted.keys().map(String::as_str).collect();
    let limit = match ledger.limit {
        Bound::Included(value) => format!("<={value}"),
        Bound::Excluded(value) => format!("<{value}"),
        Bound::Unbounded => "none".to_string(),
    };
    format!(
        "{} shelves, {items} items, gears at 9,9: {}; keys {}; queue {:?}; seen {}: {}; top {:?}; hits {}; notes {}; span empty {}; limit {limit}; label {}; waited {:?}; order {:?}; corners {} from {:?}; shape {}",
        ledger.stock.len(),
        ledger.stock.contains_key(&Shelf { row: 9, column: 9 }),
        keys.join(","),
        ledger.queue,
        ledger.seen.len(),
        ledger.seen.contains(&8),
        ledger.heap.peek(),
        ledger.hits.get(),
        ledger.notes.borrow(),
        ledger.span.is_empty(),
        ledger.label,
        ledger.waited,
        ledger.order,
        ledger.corners.len(),
        ledger.corners.first(),
        ledger.shape,
    )
}

/// Runs in the worker: works each ledger it is sent and sends it back.
pub fn keep_ledger(scope: WorkerScope<Ledger, Ledger>) {
    let replying = scope.clone();
    scope
        .on_message(move |ledger: Ledger| replying.post(&worked(ledger)))
        .forget();
}

pub fn wire(page: &Page) -> Result<(), PageError> {
    let result = page.element("ledger-result")?;
    let worker: Worker<Ledger, Ledger> = match Worker::spawn(page.scope(), keep_ledger) {
        Ok(worker) => worker,
        Err(error) => {
            show(
                &result,
                &format!("Ledger: {}", rydshift::web::Error::from(error)),
            );
            return Ok(());
        }
    };
    let answered = result.clone();
    worker
        .on_message(move |ledger: Ledger| show(&answered, &summary(&ledger)))
        .forget();
    page.on_click("ledger-send", move || {
        show(&result, "Ledger: in the worker");
        worker.post(&opened());
    })
}
