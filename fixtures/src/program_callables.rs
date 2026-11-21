//! A type of the program's that implements the function traits: called as itself, which runs the
//! impl's method, and handed to generic code that calls it as a function, inside what holds it,
//! a range or an io adapter among them, or lent, held by a type that declares the bound itself,
//! bound beside it by a trait of the crate's, and dropped by that code as itself.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;
use std::mem::ManuallyDrop;
use std::ops::{Add, AddAssign};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

/// What adds its step to what it is handed, counting its calls.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Adder {
    pub step: u32,
    pub calls: u32,
}

impl FnOnce<(u32,)> for Adder {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: (u32,)) -> u32 {
        self.call_mut(arguments)
    }
}

impl FnMut<(u32,)> for Adder {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.calls = self.calls.saturating_add(1);
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Adder {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn applied_twice<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    function(function(value))
}

fn applied_counting<F: FnMut(u32) -> u32>(mut function: F, value: u32) -> u32 {
    let first = function(value);
    function(first)
}

pub fn called_directly() {
    let mut adder = Adder { step: 3, calls: 0 };
    println!("{}", adder(4));
    println!("{}", adder.call_mut((5,)));
    println!("calls {}", adder.calls);
}

pub fn handed_to_generic_code() {
    println!("{}", applied_twice(Adder { step: 2, calls: 0 }, 1));
    println!("{}", applied_counting(Adder { step: 10, calls: 0 }, 1));
}

fn applied_each<F: Fn(u32) -> u32>(steps: Vec<F>, value: u32) -> u32 {
    steps.iter().fold(value, |sum, step| step(sum))
}

fn applied_maybe<F: Fn(u32) -> u32>(step: Option<F>, value: u32) -> u32 {
    step.map_or(value, |step| step(value))
}

fn applied_paired<F: Fn(u32) -> u32>(paired: (F, u32), boxed: Box<F>, both: [F; 2]) -> u32 {
    let (step, value) = paired;
    both.iter().fold(boxed(step(value)), |sum, step| step(sum))
}

fn applied_borrowed<F: Fn(u32) -> u32>(step: &F, value: u32) -> u32 {
    step(step(value))
}

/// Each moved inside an option, a tuple, a box, an array or a vector, and one lent.
pub fn handed_inside() {
    let steps = vec![Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 }];
    println!("{}", applied_each(steps, 10));
    println!("{}", applied_maybe(Some(Adder { step: 5, calls: 0 }), 1));
    println!("{}", applied_maybe(None::<Adder>, 1));
    println!(
        "{}",
        applied_paired(
            (Adder { step: 1, calls: 0 }, 1),
            Box::new(Adder { step: 10, calls: 0 }),
            [
                Adder {
                    step: 100,
                    calls: 0
                },
                Adder {
                    step: 1000,
                    calls: 0
                }
            ],
        )
    );
    let lent = Adder { step: 7, calls: 0 };
    println!("{} {}", applied_borrowed(&lent, 0), lent.step);
}

fn held<F: Fn(u32) -> u32>(step: F) -> F {
    step
}

fn held_inside<F: Fn(u32) -> u32>(first: F, second: F) -> (Option<F>, Vec<F>) {
    (Some(first), vec![second])
}

/// Each given back by generic code that took it as a function: the value again, whose fields read
/// and whose impl runs as before.
pub fn given_back() {
    let kept = held(Adder { step: 4, calls: 0 });
    println!("{} {}", kept.step, kept(1));
    println!("calls {}", kept.calls);
    let (first, rest) = held_inside(Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 });
    let first_step = first.map_or(0, |adder| adder.step);
    println!(
        "{} {}",
        first_step,
        rest.iter().map(|adder| adder.step).sum::<u32>()
    );
}

/// What holds a function it applies, generic at it.
pub struct Holder<F> {
    pub label: &'static str,
    pub step: F,
}

/// Which of two functions a value holds.
pub enum Either<F> {
    First(F),
    Second(u32, F),
}

fn applied_held<F: Fn(u32) -> u32>(holder: Holder<F>, value: u32) -> (u32, Holder<F>) {
    ((holder.step)(value), holder)
}

fn applied_lent<F: Fn(u32) -> u32>(holder: &Holder<F>, value: u32) -> u32 {
    (holder.step)((holder.step)(value))
}

fn applied_either<F: Fn(u32) -> u32>(either: &Either<F>) -> u32 {
    match either {
        Either::First(step) => step(1),
        Either::Second(value, step) => step(*value),
    }
}

#[expect(
    clippy::ptr_arg,
    reason = "the fixture hands generic code a borrowed vector of the program's values"
)]
fn applied_borrowed_each<F: Fn(u32) -> u32>(steps: &Vec<F>, value: u32) -> u32 {
    steps.iter().fold(value, |sum, step| step(sum))
}

fn reordered<F: Fn(u32) -> u32>(steps: &mut Vec<F>) -> u32 {
    steps.reverse();
    let last = steps.pop();
    let applied = steps.iter().fold(0, |sum, step| step(sum));
    applied.saturating_add(last.map_or(0, |step| step(0)))
}

fn applied_slice<F: Fn(u32) -> u32>(steps: &mut [F]) -> u32 {
    steps.swap(0, 1);
    steps.first().map_or(0, |step| step(0))
}

fn applied_once<F: FnOnce(u32) -> u32>(step: F) -> u32 {
    step(5)
}

/// Each held in a struct's or an enum's field, moved or lent, and in a vector or a slice lent
/// shared or mutably: what the callee changes reaches the caller's own.
pub fn held_in_fields() {
    let holder = Holder {
        label: "plus three",
        step: Adder { step: 3, calls: 0 },
    };
    let (applied, holder) = applied_held(holder, 1);
    println!("{applied} {} {}", holder.label, holder.step.step);
    println!("{}", applied_lent(&holder, 10));
    println!(
        "{}",
        applied_either(&Either::First(Adder { step: 2, calls: 0 }))
    );
    println!(
        "{}",
        applied_either(&Either::Second(40, Adder { step: 2, calls: 0 }))
    );
    let mut steps = vec![
        Adder { step: 1, calls: 0 },
        Adder { step: 10, calls: 0 },
        Adder {
            step: 100,
            calls: 0,
        },
    ];
    println!("{}", applied_borrowed_each(&steps, 0));
    println!("{} {}", reordered(&mut steps), steps.len());
    println!(
        "{:?}",
        steps.iter().map(|adder| adder.step).collect::<Vec<_>>()
    );
    println!("{}", applied_slice(&mut steps));
    println!(
        "{:?}",
        steps.iter().map(|adder| adder.step).collect::<Vec<_>>()
    );
}

/// A chain of steps, each holding the rest: a type that holds itself.
pub struct Chain<F> {
    pub step: F,
    pub rest: Option<Box<Chain<F>>>,
}

/// A list that holds itself and no step, handed beside one.
pub struct Labels {
    pub label: &'static str,
    pub rest: Option<Box<Labels>>,
}

fn applied_chain<F: Fn(u32) -> u32>(chain: &Chain<F>, value: u32) -> u32 {
    let applied = (chain.step)(value);
    match &chain.rest {
        Some(rest) => applied_chain(rest, applied),
        None => applied,
    }
}

fn chain_given_back<F: Fn(u32) -> u32>(chain: Chain<F>) -> Chain<F> {
    chain
}

fn labelled<F: Fn(u32) -> u32>(labels: &Labels, step: F) -> String {
    let mut written = format!("{}", step(0));
    let mut next = Some(labels);
    while let Some(label) = next {
        written.push(' ');
        written.push_str(label.label);
        next = label.rest.as_deref();
    }
    written
}

pub fn held_in_chains() {
    let chain = Chain {
        step: Adder { step: 1, calls: 0 },
        rest: Some(Box::new(Chain {
            step: Adder { step: 10, calls: 0 },
            rest: Some(Box::new(Chain {
                step: Adder {
                    step: 100,
                    calls: 0,
                },
                rest: None,
            })),
        })),
    };
    println!("{}", applied_chain(&chain, 0));
    let chain = chain_given_back(chain);
    let mut steps = Vec::new();
    let mut next = Some(&chain);
    while let Some(link) = next {
        steps.push(link.step.step);
        next = link.rest.as_deref();
    }
    println!("{steps:?} {}", applied_chain(&chain, 5));
    let labels = Labels {
        label: "first",
        rest: Some(Box::new(Labels {
            label: "second",
            rest: None,
        })),
    };
    println!("{}", labelled(&labels, Adder { step: 7, calls: 0 }));
}

fn kept<F: Fn(u32) -> u32>(step: F) -> Rc<F> {
    Rc::new(step)
}

fn applied_shared<F: Fn(u32) -> u32>(shared: Rc<F>, value: u32) -> u32 {
    (*shared)(value)
}

fn applied_atomically<F: Fn(u32) -> u32>(shared: &Arc<F>, value: u32) -> u32 {
    (**shared)(value)
}

fn applied_in_cell<F: Fn(u32) -> u32>(cell: &RefCell<F>, value: u32) -> u32 {
    (*cell.borrow())(value)
}

fn applied_locked<F: Fn(u32) -> u32>(lock: &Mutex<F>, value: u32) -> u32 {
    match lock.lock() {
        Ok(step) => (*step)(value),
        Err(_) => 0,
    }
}

fn applied_queue<F: Fn(u32) -> u32>(steps: VecDeque<F>, value: u32) -> (u32, VecDeque<F>) {
    (steps.iter().fold(value, |total, step| step(total)), steps)
}

fn applied_list<F: Fn(u32) -> u32>(steps: &LinkedList<F>, value: u32) -> u32 {
    steps.iter().fold(value, |total, step| step(total))
}

fn applied_named<F: Fn(u32) -> u32>(
    steps: &HashMap<&'static str, F>,
    name: &str,
    value: u32,
) -> Option<u32> {
    steps.get(name).map(|step| step(value))
}

fn applied_in_order<F: Fn(u32) -> u32>(
    steps: BTreeMap<u32, F>,
    value: u32,
) -> (u32, BTreeMap<u32, F>) {
    (steps.values().fold(value, |total, step| step(total)), steps)
}

fn applied_result<F: Fn(u32) -> u32>(step: Result<F, u32>, value: u32) -> Result<u32, u32> {
    step.map(|step| step(value))
}

fn succeeded<F: Fn(u32) -> u32>(step: F) -> Result<F, u32> {
    Ok(step)
}

fn applied_with_clone<F: Fn(u32) -> u32 + Clone>(step: &F, value: u32) -> (u32, F) {
    let copy = step.clone();
    (copy(value).saturating_add(step(value)), copy)
}

fn shown<F: Fn(u32) -> u32 + Debug>(step: &F) -> String {
    format!("{step:?}")
}

fn unique<F: Fn(u32) -> u32 + Hash + Eq>(steps: Vec<F>) -> HashSet<F> {
    steps.into_iter().collect()
}

fn applied_ordered<F: Fn(u32) -> u32 + Ord>(steps: &BTreeSet<F>, value: u32) -> Vec<u32> {
    steps.iter().map(|step| step(value)).collect()
}

fn largest<F: Fn(u32) -> u32 + Ord>(steps: BinaryHeap<F>) -> Option<u32> {
    steps.peek().map(|step| step(0))
}

fn downgraded<F: Fn(u32) -> u32>(shared: &Rc<F>) -> Weak<F> {
    Rc::downgrade(shared)
}

fn reversed<F: Fn(u32) -> u32>(step: F) -> Reverse<F> {
    Reverse(step)
}

fn applied_unwrapped<F: Fn(u32) -> u32>(step: ManuallyDrop<F>, value: u32) -> u32 {
    (*step)(value)
}

/// Held in the standard library's containers, cells and locks, and bound beside other traits.
pub fn held_in_std_containers() {
    let adder = |step: u32| Adder { step, calls: 0 };
    let shared = kept(adder(1));
    println!("{} {}", shared.step, applied_shared(Rc::clone(&shared), 10));
    println!("{} {}", shared.step, Rc::strong_count(&shared));
    let atomic = Arc::new(adder(2));
    println!("{} {}", applied_atomically(&atomic, 10), atomic.step);
    let cell = RefCell::new(adder(3));
    println!("{} {}", applied_in_cell(&cell, 10), cell.borrow().step);
    let lock = Mutex::new(adder(4));
    println!("{}", applied_locked(&lock, 10));
    let (total, queue) = applied_queue(VecDeque::from([adder(1), adder(10)]), 0);
    println!(
        "{total} {:?}",
        queue.iter().map(|step| step.step).collect::<Vec<_>>()
    );
    let list: LinkedList<Adder> = [adder(5), adder(6)].into_iter().collect();
    println!("{} {}", applied_list(&list, 0), list.len());
    let named = HashMap::from([("one", adder(1)), ("two", adder(2))]);
    println!(
        "{:?} {:?} {:?}",
        applied_named(&named, "two", 5),
        applied_named(&named, "three", 5),
        named.get("one").map(|step| step.step)
    );
    let (total, ordered) = applied_in_order(BTreeMap::from([(2, adder(20)), (1, adder(10))]), 1);
    println!("{total} {:?}", ordered.keys().collect::<Vec<_>>());
    println!(
        "{:?} {:?}",
        applied_result(Ok::<Adder, u32>(adder(7)), 1),
        applied_result(Err::<Adder, u32>(9), 1)
    );
    match succeeded(adder(8)) {
        Ok(step) => println!("{}", step.step),
        Err(code) => println!("{code}"),
    }
    let (sum, copy) = applied_with_clone(&adder(3), 1);
    println!("{sum} {}", copy.step);
    println!("{}", shown(&adder(4)));
    let set = unique(vec![adder(1), adder(2), adder(1)]);
    let mut steps: Vec<u32> = set.iter().map(|step| step.step).collect();
    steps.sort_unstable();
    println!("{} {steps:?}", set.len());
    let tree = BTreeSet::from([adder(30), adder(10), adder(20)]);
    println!("{:?} {}", applied_ordered(&tree, 1), tree.len());
    println!(
        "{:?}",
        largest(BinaryHeap::from([adder(3), adder(9), adder(5)]))
    );
    let weak = downgraded(&shared);
    println!("{:?}", weak.upgrade().map(|step| step.step));
    let Reverse(back) = reversed(adder(11));
    println!("{}", back.step);
    println!("{}", applied_unwrapped(ManuallyDrop::new(adder(12)), 1));
}

fn entered<F: Fn(u32) -> u32>(
    steps: &mut HashMap<u32, F>,
) -> std::collections::hash_map::Entry<'_, u32, F> {
    steps.entry(1)
}

fn applied_entry<F: Fn(u32) -> u32>(entry: std::collections::hash_map::Entry<'_, u32, F>) -> u32 {
    match entry {
        std::collections::hash_map::Entry::Occupied(occupied) => occupied.get()(1),
        std::collections::hash_map::Entry::Vacant(_) => 0,
    }
}

/// Held in a map's entry, handed to generic code and given back by it.
pub fn held_in_entries() {
    let mut steps = HashMap::from([(1, Adder { step: 3, calls: 0 })]);
    println!("{}", applied_entry(steps.entry(1)));
    match entered(&mut steps) {
        std::collections::hash_map::Entry::Occupied(occupied) => {
            println!("{}", occupied.get().step)
        }
        std::collections::hash_map::Entry::Vacant(_) => println!("vacant"),
    }
    println!("{}", applied_entry(steps.entry(2)));
}

fn borrowed<F: Fn(u32) -> u32>(cell: &RefCell<F>) -> std::cell::Ref<'_, F> {
    cell.borrow()
}

fn applied_borrow<F: Fn(u32) -> u32>(step: std::cell::Ref<'_, F>) -> u32 {
    (*step)(1)
}

fn applied_lock<F: Fn(u32) -> u32>(guard: std::sync::MutexGuard<'_, F>) -> u32 {
    (*guard)(2)
}

/// Held in a cell's guard and a lock's, handed to generic code and given back by it.
pub fn held_in_guards() {
    let cell = RefCell::new(Adder { step: 4, calls: 0 });
    println!("{}", applied_borrow(cell.borrow()));
    let step = borrowed(&cell);
    println!("{}", step.step);
    drop(step);
    println!("{}", cell.borrow().step);
    let lock = Mutex::new(Adder { step: 5, calls: 0 });
    if let Ok(guard) = lock.lock() {
        println!("{}", applied_lock(guard));
    }
}

/// What says when it is dropped.
pub struct Loud {
    pub name: &'static str,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

impl FnOnce<(u32,)> for Loud {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        println!("called once {}", self.name);
        arguments.0
    }
}

impl FnMut<(u32,)> for Loud {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(1)
    }
}

impl Fn<(u32,)> for Loud {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(2)
    }
}

/// What adds its step, and reads as an empty reader, which `Read`'s adapters hold.
pub struct Spring {
    pub step: u32,
}

impl std::io::Read for Spring {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Ok(0)
    }
}

impl FnOnce<(u32,)> for Spring {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Spring {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Spring {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn ranged<F: Fn(u32) -> u32>(start: F, end: F) -> std::ops::Range<F> {
    start..end
}

fn applied_range<F: Fn(u32) -> u32>(steps: std::ops::Range<F>) -> u32 {
    (steps.end)((steps.start)(1))
}

fn applied_ends<F: Fn(u32) -> u32>(steps: &std::ops::RangeInclusive<F>) -> u32 {
    (steps.end())((steps.start())(1))
}

fn applied_open<F: Fn(u32) -> u32>(
    from: std::ops::RangeFrom<F>,
    to: std::ops::RangeTo<F>,
    through: std::ops::RangeToInclusive<F>,
) -> u32 {
    (through.end)((to.end)((from.start)(1)))
}

fn cursor_given_back<F: Fn(u32) -> u32>(step: F) -> std::io::Cursor<F> {
    let mut cursor = std::io::Cursor::new(step);
    cursor.set_position(2);
    cursor
}

fn applied_cursor<F: Fn(u32) -> u32>(cursor: &std::io::Cursor<F>) -> u32 {
    (cursor.get_ref())(u32::try_from(cursor.position()).unwrap_or(u32::MAX))
}

fn applied_readers<F: Fn(u32) -> u32>(
    taken: std::io::Take<F>,
    chained: &std::io::Chain<F, F>,
    buffered: &std::io::BufReader<F>,
) -> u32 {
    let (first, second) = chained.get_ref();
    let limit = u32::try_from(taken.limit()).unwrap_or(u32::MAX);
    (buffered.get_ref())(second(first((taken.get_ref())(limit))))
}

/// Inside a range, each end turned, and inside an io adapter that reaches what it holds by its
/// bound: a cursor, a `Take`, a `Chain` and a `BufReader`.
pub fn held_in_ranges_and_readers() {
    use std::io::Read;
    let steps = ranged(Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 });
    println!("given back range {} {}", (steps.start)(10), steps.end.step);
    println!(
        "range {}",
        applied_range(Adder { step: 3, calls: 0 }..Adder { step: 4, calls: 0 })
    );
    let inclusive = Adder { step: 5, calls: 0 }..=Adder { step: 6, calls: 0 };
    println!(
        "inclusive {} {}",
        applied_ends(&inclusive),
        inclusive.end().step
    );
    println!(
        "open {}",
        applied_open(
            Adder { step: 7, calls: 0 }..,
            ..Adder { step: 8, calls: 0 },
            ..=Adder { step: 9, calls: 0 }
        )
    );
    let cursor = cursor_given_back(Adder { step: 10, calls: 0 });
    println!(
        "cursor {} {}",
        applied_cursor(&cursor),
        cursor.get_ref().step
    );
    let chained = Spring { step: 1 }.chain(Spring { step: 2 });
    let buffered = std::io::BufReader::new(Spring { step: 3 });
    println!(
        "readers {}",
        applied_readers(Spring { step: 4 }.take(5), &chained, &buffered)
    );
    println!(
        "still readers {} {}",
        chained.get_ref().0.step,
        buffered.get_ref().step
    );
}

/// What writes, reads and adds its step, which an io adapter writes or reads through.
pub struct Pipe {
    pub step: u32,
    pub held: Vec<u8>,
}

impl std::io::Write for Pipe {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.held.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Read for Pipe {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = buffer.len().min(self.held.len());
        for (slot, byte) in buffer.iter_mut().zip(self.held.drain(..count)) {
            *slot = byte;
        }
        Ok(count)
    }
}

impl std::io::BufRead for Pipe {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        Ok(&self.held)
    }

    fn consume(&mut self, amount: usize) {
        let count = amount.min(self.held.len());
        self.held.drain(..count);
    }
}

impl FnOnce<(u32,)> for Pipe {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl FnMut<(u32,)> for Pipe {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Pipe {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn applied_writer<F: Fn(u32) -> u32 + std::io::Write>(writer: &mut std::io::BufWriter<F>) -> u32 {
    use std::io::Write;
    let wrote = writer.write_all(b"hi").is_ok();
    let flushed = writer.flush().is_ok();
    (writer.get_ref())(u32::from(wrote && flushed))
}

fn written_line<F: Fn(u32) -> u32 + std::io::Write>(writer: std::io::LineWriter<F>) -> u32 {
    use std::io::Write;
    let mut writer = writer;
    let wrote = writer.write_all(b"line\n").is_ok();
    (writer.get_ref())(u32::from(wrote))
}

fn buffered<F: Fn(u32) -> u32 + std::io::Write>(sink: F) -> std::io::BufWriter<F> {
    std::io::BufWriter::new(sink)
}

fn counted_bytes<F: Fn(u32) -> u32 + std::io::Read>(bytes: std::io::Bytes<F>) -> usize {
    bytes.filter_map(Result::ok).count()
}

#[expect(
    clippy::lines_filter_map_ok,
    reason = "the fixture counts the lines that read, past any that fail"
)]
fn counted_lines<F: Fn(u32) -> u32 + std::io::BufRead>(lines: std::io::Lines<F>) -> usize {
    lines.filter_map(Result::ok).count()
}

fn counted_pieces<F: Fn(u32) -> u32 + std::io::BufRead>(pieces: std::io::Split<F>) -> usize {
    pieces.filter_map(Result::ok).count()
}

/// Inside an io adapter that writes or reads through what it holds: what it writes or reads
/// reaches the value while generic code calls it as a function.
pub fn held_in_writers() {
    use std::io::{BufRead, Read};
    let mut writer = std::io::BufWriter::new(Pipe {
        step: 1,
        held: Vec::new(),
    });
    println!("writer {}", applied_writer(&mut writer));
    println!("written {:?}", writer.get_ref().held);
    let lined = std::io::LineWriter::new(Pipe {
        step: 2,
        held: Vec::new(),
    });
    println!("line {}", written_line(lined));
    let given = buffered(Pipe {
        step: 3,
        held: Vec::new(),
    });
    println!("given back {}", given.get_ref().step);
    let bytes = Pipe {
        step: 4,
        held: b"abc".to_vec(),
    }
    .bytes();
    println!("bytes {}", counted_bytes(bytes));
    let lines = Pipe {
        step: 5,
        held: b"a\nb\n".to_vec(),
    }
    .lines();
    println!("lines {}", counted_lines(lines));
    let pieces = Pipe {
        step: 6,
        held: b"a,b,c".to_vec(),
    }
    .split(b',');
    println!("pieces {}", counted_pieces(pieces));
}

/// What scales what it is handed by its factor, by impls generic at the factor's type.
#[derive(Clone, Copy, Debug)]
pub struct Scaled<T> {
    pub factor: T,
}

impl<T: Copy + Into<u32>> FnOnce<(u32,)> for Scaled<T> {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl<T: Copy + Into<u32>> FnMut<(u32,)> for Scaled<T> {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl<T: Copy + Into<u32>> Fn<(u32,)> for Scaled<T> {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_mul(self.factor.into())
    }
}

/// What holds a function it applies, bounded by the trait it calls it by.
pub struct Bounded<F: FnMut(u32) -> u32> {
    pub label: &'static str,
    pub step: F,
}

impl<F: FnMut(u32) -> u32> Bounded<F> {
    fn applied(&mut self, value: u32) -> u32 {
        (self.step)(value)
    }
}

/// Each held by a type that declares the bound itself, its impls plain or generic: built, called
/// through the holder's method and as itself, its fields read and written in place, and moved
/// out of the holder.
pub fn held_by_bounded() {
    let mut bounded = Bounded {
        label: "bounded",
        step: Adder { step: 4, calls: 0 },
    };
    println!("{} {}", bounded.applied(1), bounded.applied(2));
    println!(
        "{} {} {:?}",
        bounded.label, bounded.step.calls, bounded.step
    );
    bounded.step.step = 40;
    bounded.step.calls = 0;
    println!("{} {}", (bounded.step)(1), bounded.applied(1));
    println!("{}", bounded.step.calls);
    let Bounded { step, label } = bounded;
    println!("{label} {} {}", step.step, step(2));
    let mut scaled = Bounded {
        label: "scaled",
        step: Scaled { factor: 3_u8 },
    };
    println!("{} {}", scaled.applied(5), scaled.step.factor);
    scaled.step.factor = 7;
    println!("{} {:?}", scaled.applied(5), scaled.step);
}

fn copied_back<F: Fn(u32) -> u32 + Copy>(function: F) -> (u32, F) {
    (function(2), function)
}

fn replaced<F: Fn(u32) -> u32 + Copy>(place: &mut F, other: F) -> u32 {
    let before = place(1);
    *place = other;
    before.saturating_add(place(1))
}

fn written_by_debug<F: Fn(u32) -> u32 + Copy + Debug>(function: F) -> String {
    format!("{function:?} {}", function(3))
}

/// Each `Copy`, handed to generic code bounded by `Copy` that gives it back, writes another in
/// its place, and writes it by its `Debug`.
pub fn copied_through_generic_code() {
    let (applied, back) = copied_back(Scaled { factor: 4_u8 });
    println!("{applied} {}", back.factor);
    let mut place = Scaled { factor: 2_u16 };
    println!(
        "{} {}",
        replaced(&mut place, Scaled { factor: 5 }),
        place.factor
    );
    println!("{}", written_by_debug(Scaled { factor: 6_u8 }));
}

/// What says what it is.
pub trait Described: Debug {
    const KIND: &'static str;
    type Part: Debug;

    fn described(&self) -> String;
    fn part(&self) -> Self::Part;
    fn bumped(&mut self);
    fn doubled(self) -> Self;
    fn fresh() -> Self;

    fn labelled(&self) -> String {
        format!("{} {self:?}", Self::KIND)
    }
}

impl Described for Adder {
    const KIND: &'static str = "adder";
    type Part = u32;

    fn described(&self) -> String {
        format!("adds {} after {} calls", self.step, self.calls)
    }

    fn part(&self) -> u32 {
        self.step
    }

    fn bumped(&mut self) {
        self.step = self.step.saturating_add(1);
    }

    fn doubled(self) -> Self {
        Adder {
            step: self.step.saturating_mul(2),
            calls: self.calls,
        }
    }

    fn fresh() -> Self {
        Adder { step: 5, calls: 0 }
    }
}

/// What counts up, called or stepped, from its default of none.
#[derive(Debug, Default)]
pub struct Counter {
    pub count: u32,
}

impl FnOnce<()> for Counter {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: ()) -> u32 {
        self.call_mut(arguments)
    }
}

impl FnMut<()> for Counter {
    extern "rust-call" fn call_mut(&mut self, _arguments: ()) -> u32 {
        self.count = self.count.saturating_add(1);
        self.count
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        (self.count < 4).then(|| {
            self.count = self.count.saturating_add(1);
            self.count
        })
    }
}

impl Add for Adder {
    type Output = Adder;

    fn add(self, other: Adder) -> Adder {
        Adder {
            step: self.step.saturating_add(other.step),
            calls: self.calls.saturating_add(other.calls),
        }
    }
}

impl AddAssign<u32> for Adder {
    fn add_assign(&mut self, step: u32) {
        self.step = self.step.saturating_add(step);
    }
}

fn combined<F: Fn(u32) -> u32 + Add<Output = F>>(first: F, second: F) -> (u32, F) {
    let both = first + second;
    (both(1), both)
}

fn grown<F: Fn(u32) -> u32 + AddAssign<u32>>(mut function: F) -> u32 {
    function += 3;
    function(1)
}

fn counted<F: FnMut() -> u32 + Iterator<Item = u32> + Default>() -> (u32, Vec<u32>) {
    let mut made = F::default();
    let called = made();
    (called, made.collect())
}

fn made_fresh<F: Fn(u32) -> u32 + Described>() -> u32 {
    F::fresh()(2)
}

fn described_and_applied<F: Fn(u32) -> u32 + Described>(mut function: F) -> (String, u32, F) {
    function.bumped();
    let text = format!(
        "{} {} {:?} {}",
        F::KIND,
        function.described(),
        function.part(),
        function.labelled()
    );
    let applied = function(1);
    (text, applied, function.doubled())
}

/// Each bound beside its function trait by a trait of the crate's: its constant, its associated
/// type, its methods by reference, by mutable reference and by value giving back another, one
/// that makes a new value, and a default method that reads a supertrait of it; and one that is an
/// iterator too, made by its `Default` in generic code.
pub fn bound_by_crate_traits() {
    let (text, applied, back) = described_and_applied(Adder { step: 2, calls: 0 });
    println!("{text}");
    println!("{applied} {back:?} {}", back(1));
    println!("{}", made_fresh::<Adder>());
    println!("{:?}", counted::<Counter>());
}

/// Each bound by an operator's trait beside its function trait: one whose right-hand side and
/// output are its own type, and one that changes it in place.
pub fn bound_by_operators() {
    let (applied, both) = combined(Adder { step: 1, calls: 0 }, Adder { step: 10, calls: 2 });
    println!("{applied} {both:?}");
    println!("{}", grown(Adder { step: 2, calls: 0 }));
}

/// Each dropped by generic code as itself, once: after a call by `FnOnce` took it, and as the
/// callee lets go of one it called by `Fn`.
pub fn dropped_by_generic_code() {
    println!("{}", applied_once(Loud { name: "once" }));
    println!("{}", applied_twice(Loud { name: "twice" }, 1));
    println!("end");
}

pub fn main() {
    called_directly();
    handed_to_generic_code();
    handed_inside();
    given_back();
    held_in_fields();
    held_in_chains();
    held_in_std_containers();
    held_in_entries();
    held_in_guards();
    held_in_ranges_and_readers();
    held_in_writers();
    held_by_bounded();
    copied_through_generic_code();
    bound_by_crate_traits();
    bound_by_operators();
    dropped_by_generic_code();
}
