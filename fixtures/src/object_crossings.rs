//! Closures generic code takes as functions, named by what crosses to it and back: trait objects
//! of the crate's traits, boxed, lent and lent mutably, whose methods take and give the closure;
//! a boxed `dyn Future` that gives one; a map's entries and a heap's guard handed to it, whose
//! writes reach the caller's map and heap; projections that resolve to closures; iterators of
//! closures handed to the methods of impls, to a trait's default method and to generic code that
//! bound them as iterators, cloned, written and stepped from the back there as the caller's are,
//! and values and objects of such impls, whose types name what a bound gives, handed to generic
//! code bound by their traits; and boxed objects of an impl that takes the closure as a function,
//! consumed by a method that takes the box.

use std::cmp::Ordering;
use std::collections::binary_heap::PeekMut;
use std::collections::{BTreeMap, BinaryHeap, HashMap, btree_map, hash_map};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

fn step(by: u8) -> impl Fn(u8) -> u8 + Clone + 'static {
    move |value| value.wrapping_add(by)
}

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

trait Handler<F: Fn(u8) -> u8> {
    fn handle(&self, function: &F, value: u8) -> u8;
    fn bump(&mut self);
}

struct Doubler(u8);

impl<F: Fn(u8) -> u8> Handler<F> for Doubler {
    fn handle(&self, function: &F, value: u8) -> u8 {
        function(value).wrapping_mul(2).wrapping_add(self.0)
    }

    fn bump(&mut self) {
        self.0 += 1;
    }
}

impl Drop for Doubler {
    fn drop(&mut self) {
        println!("drop doubler {}", self.0);
    }
}

trait Maker<F> {
    fn make(&self) -> F;
    fn take(&self, function: F) -> u8;
}

struct Kept<F>(F);

impl<F: Fn(u8) -> u8 + Clone> Maker<F> for Kept<F> {
    fn make(&self) -> F {
        self.0.clone()
    }

    fn take(&self, function: F) -> u8 {
        function(1) + (self.0)(1)
    }
}

fn boxed_handle<F: Fn(u8) -> u8>(handler: Box<dyn Handler<F>>, function: F) -> u8 {
    handler.handle(&function, 3)
}

fn lent_handle<F: Fn(u8) -> u8>(handler: &dyn Handler<F>, function: &F) -> u8 {
    handler.handle(function, 4)
}

fn bumped_handle<F: Fn(u8) -> u8>(handler: &mut dyn Handler<F>, function: F) -> u8 {
    handler.bump();
    handler.handle(&function, 5)
}

fn made_handler<F: Fn(u8) -> u8>(start: u8) -> Box<dyn Handler<F>> {
    Box::new(Doubler(start))
}

fn made_from<F: Fn(u8) -> u8>(maker: &dyn Maker<F>, function: F) -> u8 {
    (maker.make())(4) + maker.take(function)
}

fn objects() {
    println!("{}", boxed_handle(Box::new(Doubler(1)), step(2)));
    let mut doubler = Doubler(10);
    println!("{}", lent_handle(&doubler, &step(3)));
    println!("{}", bumped_handle(&mut doubler, step(4)));
    println!("kept {}", doubler.0);
    let made = made_handler(20);
    println!("{}", made.handle(&step(5), 6));
    drop(made);
    println!("{}", made_from(&Kept(step(6)), step(7)));
}

fn polled<F: Fn() -> i32>(mut future: Pin<Box<dyn Future<Output = F>>>) -> i32 {
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(function) => function(),
        Poll::Pending => -1,
    }
}

fn future_of<F: Fn() -> i32 + 'static>(function: F) -> Pin<Box<dyn Future<Output = F>>> {
    Box::pin(async move { function })
}

fn futures() {
    let base = 30;
    println!("{}", polled(Box::pin(async move { offset(base, 1) })));
    let mut given = future_of(offset(base, 2));
    let mut context = Context::from_waker(Waker::noop());
    if let Poll::Ready(function) = given.as_mut().poll(&mut context) {
        println!("given {}", function());
    }
}

fn hash_inserted<F: Fn() -> i32>(entry: hash_map::Entry<'_, u8, F>, function: F) -> i32 {
    entry.or_insert(function)()
}

fn hash_replaced<F: Fn() -> i32>(
    mut entry: hash_map::OccupiedEntry<'_, u8, F>,
    function: F,
) -> i32 {
    entry.insert(function)()
}

fn tree_inserted<F: Fn() -> i32>(entry: btree_map::Entry<'_, u8, F>, function: F) -> i32 {
    entry.or_insert(function)()
}

fn tree_vacant<F: Fn() -> i32>(entry: btree_map::VacantEntry<'_, u8, F>, function: F) -> i32 {
    entry.insert(function)()
}

fn entries() {
    let base = 40;
    let mut hashed = HashMap::new();
    println!("{}", hash_inserted(hashed.entry(1), offset(base, 1)));
    println!("{}", hash_inserted(hashed.entry(1), offset(base, 2)));
    if let hash_map::Entry::Occupied(occupied) = hashed.entry(1) {
        println!("{}", hash_replaced(occupied, offset(base, 3)));
    }
    println!("{:?}", hashed.get(&1).map(|function| function()));
    let mut ordered = BTreeMap::new();
    ordered.insert(5, offset(base, 5));
    println!("{}", tree_inserted(ordered.entry(2), offset(base, 4)));
    println!("{}", tree_inserted(ordered.entry(5), offset(base, 6)));
    if let btree_map::Entry::Vacant(vacant) = ordered.entry(9) {
        println!("{}", tree_vacant(vacant, offset(base, 7)));
    }
    println!(
        "{:?}",
        ordered
            .iter()
            .map(|(key, function)| (*key, function()))
            .collect::<Vec<_>>()
    );
}

struct Job<F> {
    priority: u8,
    run: F,
}

impl<F> PartialEq for Job<F> {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority
    }
}

impl<F> Eq for Job<F> {}

impl<F> PartialOrd for Job<F> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<F> Ord for Job<F> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority)
    }
}

fn lowered<F: Fn() -> i32>(mut top: PeekMut<'_, Job<F>>) -> i32 {
    top.priority = 0;
    (top.run)()
}

fn passed_on<F: Fn() -> i32>(top: PeekMut<'_, Job<F>>) -> PeekMut<'_, Job<F>> {
    top
}

fn heaps() {
    let base = 50;
    let mut heap = BinaryHeap::new();
    for (priority, by) in [(3, 1), (7, 2), (5, 3)] {
        heap.push(Job {
            priority,
            run: offset(base, by),
        });
    }
    if let Some(top) = heap.peek_mut() {
        println!("{}", lowered(top));
    }
    if let Some(top) = heap.peek_mut() {
        let mut back = passed_on(top);
        back.priority = 1;
        println!("back {}", (back.run)());
    }
    let order: Vec<(u8, i32)> = heap
        .into_sorted_vec()
        .iter()
        .map(|job| (job.priority, (job.run)()))
        .collect();
    println!("{order:?}");
}

trait Container<F> {
    type Items;
    fn made(function: F) -> Self::Items;
    fn total(items: &Self::Items) -> i32;
}

struct Bag;

impl<F: Fn() -> i32 + Clone> Container<F> for Bag {
    type Items = Vec<F>;

    fn made(function: F) -> Vec<F> {
        vec![function.clone(), function]
    }

    fn total(items: &Vec<F>) -> i32 {
        items.iter().map(|function| function()).sum()
    }
}

fn run_items<F: Fn() -> i32, I: Iterator<Item = F>>(items: I) -> i32 {
    items.map(|function| function()).sum()
}

fn contained<F: Fn() -> i32, C: Container<F>>(function: F) -> (C::Items, i32) {
    let items = C::made(function);
    let total = C::total(&items);
    (items, total)
}

fn projections() {
    let base = 60;
    println!(
        "{}",
        run_items(vec![offset(base, 1), offset(base, 2)].into_iter())
    );
    let (items, total) = contained::<_, Bag>(offset(base, 3));
    println!(
        "{total} {}",
        items.iter().map(|function| function()).sum::<i32>()
    );
}

struct Stepper<I>(I, i32);

impl<I: Iterator<Item = F>, F: Fn() -> i32> Stepper<I> {
    fn total(self) -> i32 {
        self.0.map(|function| function()).sum::<i32>() + self.1
    }

    fn first(&mut self) -> Option<i32> {
        self.0.next().map(|function| function())
    }
}

trait Summed {
    fn summed(self) -> i32;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Summed for Stepper<I> {
    fn summed(self) -> i32 {
        self.total() * 2
    }
}

trait Steps<I: Iterator<Item = F>, F: Fn() -> i32> {
    fn base(&self) -> i32;

    fn stepped(&self, items: I) -> i32 {
        items.map(|function| function()).sum::<i32>() + self.base()
    }
}

struct Tally(i32);

impl<I: Iterator<Item = F>, F: Fn() -> i32> Steps<I, F> for Tally {
    fn base(&self) -> i32 {
        self.0
    }
}

trait Advance {
    fn advance(&mut self) -> Option<i32>;
    fn remaining(&self) -> usize;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Advance for Stepper<I> {
    fn advance(&mut self) -> Option<i32> {
        self.0.next().map(|function| function())
    }

    fn remaining(&self) -> usize {
        self.0.size_hint().0
    }
}

#[expect(
    clippy::suspicious_map,
    reason = "the parameters' names collide with those of `map`'s own declaration, which the case holds"
)]
fn run_all<A, I: Iterator<Item = F>, F: Fn() -> i32>(items: I, _a: A) -> usize {
    items.map(|f| f()).count()
}

fn summed_of<T: Summed>(value: T) -> i32 {
    value.summed()
}

fn advanced<T: Advance>(value: &mut T) -> Option<i32> {
    value.advance()
}

fn iterated_impls() {
    let base = 80;
    println!(
        "{}",
        Stepper(vec![offset(base, 1), offset(base, 2)].into_iter(), 3).total()
    );
    let mut stepper = Stepper(vec![offset(base, 4), offset(base, 5)].into_iter(), 6);
    println!("{:?} {}", stepper.first(), stepper.total());
    println!("{}", Stepper(vec![offset(base, 7)].into_iter(), 8).summed());
    println!(
        "{}",
        Tally(9).stepped(vec![offset(base, 10), offset(base, 11)].into_iter())
    );
    println!(
        "{}",
        run_all(vec![offset(base, 12), offset(base, 13)].into_iter(), ())
    );
    println!(
        "{}",
        summed_of(Stepper(vec![offset(base, 14)].into_iter(), 15))
    );
    let mut advancing = Stepper(
        vec![offset(base, 16), offset(base, 17), offset(base, 18)].into_iter(),
        0,
    );
    println!("{:?}", advanced(&mut advancing));
    {
        let lent: &mut dyn Advance = &mut advancing;
        println!("{:?}", lent.advance());
    }
    let shared: &dyn Advance = &advancing;
    println!("{}", shared.remaining());
    println!("{:?}", advancing.first());
    let mut boxed: Box<dyn Advance> = Box::new(Stepper(vec![offset(base, 19)].into_iter(), 0));
    println!(
        "{:?} {:?} {}",
        boxed.advance(),
        boxed.advance(),
        boxed.remaining()
    );
}

struct Named<F>(&'static str, F);

impl<F> fmt::Debug for Named<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

fn cloned_steps<I: Iterator<Item = F> + Clone, F: Fn() -> i32>(mut items: I) -> (i32, i32) {
    let first = items.next().map_or(0, |function| function());
    let copy = items.clone();
    let rest: i32 = items.map(|function| function()).sum();
    (first + rest, copy.map(|function| function()).sum())
}

fn back_steps<I: DoubleEndedIterator<Item = F> + ExactSizeIterator, F: Fn() -> i32>(
    mut items: I,
) -> (usize, Option<i32>, Option<i32>, usize) {
    let length = items.len();
    let last = items.next_back().map(|function| function());
    let first = items.next().map(|function| function());
    (length, last, first, items.len())
}

fn shown<I: Iterator<Item = Named<F>> + fmt::Debug, F: Fn() -> i32>(items: I) -> String {
    let text = format!("{items:?}");
    let total: i32 = items.map(|named| (named.1)()).sum();
    format!("{text} {total}")
}

fn bounded_views() {
    let base = 90;
    println!(
        "{:?}",
        cloned_steps(vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter())
    );
    println!(
        "{:?}",
        back_steps(vec![offset(base, 4), offset(base, 5), offset(base, 6)].into_iter())
    );
    println!(
        "{}",
        shown(
            vec![
                Named("seven", offset(base, 7)),
                Named("eight", offset(base, 8))
            ]
            .into_iter()
        )
    );
}

trait Weighing {
    type Elem;
    fn weight(&self, elem: &Self::Elem) -> i32;
}

struct Labels;

impl Weighing for Labels {
    type Elem = String;

    fn weight(&self, elem: &String) -> i32 {
        i32::try_from(elem.len()).unwrap_or(i32::MAX)
    }
}

struct Packed<I, C: Weighing>(I, C, C::Elem);

impl<I: Iterator<Item = F>, F: Fn() -> i32, C: Weighing> Advance for Packed<I, C> {
    fn advance(&mut self) -> Option<i32> {
        self.0
            .next()
            .map(|function| function() + self.1.weight(&self.2))
    }

    fn remaining(&self) -> usize {
        self.0.size_hint().0
    }
}

fn packed() {
    let base = 100;
    let mut packed = Packed(
        vec![offset(base, 1), offset(base, 2), offset(base, 3)].into_iter(),
        Labels,
        String::from("abc"),
    );
    println!("{:?}", advanced(&mut packed));
    println!("{:?} {}", packed.advance(), packed.remaining());
    let mut boxed: Box<dyn Advance> = Box::new(Packed(
        vec![offset(base, 4)].into_iter(),
        Labels,
        String::from("de"),
    ));
    println!("{:?} {}", boxed.advance(), boxed.remaining());
}

trait Run<F: Fn() -> i32> {
    fn run(self: Box<Self>) -> i32;
    fn peek(&self) -> i32;
}

struct Runner<F>(F, i32);

impl<F: Fn() -> i32> Run<F> for Runner<F> {
    fn run(self: Box<Self>) -> i32 {
        (self.0)() + self.1
    }

    fn peek(&self) -> i32 {
        (self.0)()
    }
}

struct Noisy(i32);

impl Noisy {
    fn value(&self) -> i32 {
        self.0
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop noisy {}", self.0);
    }
}

fn noisy(value: i32) -> impl Fn() -> i32 + 'static {
    let held = Noisy(value);
    move || held.value()
}

fn run_boxed<F: Fn() -> i32>(runner: Box<dyn Run<F>>) -> i32 {
    runner.peek() + runner.run()
}

fn boxes() {
    let boxed: Box<dyn Run<_>> = Box::new(Runner(offset(70, 1), 2));
    println!("{}", boxed.run());
    let held: Box<dyn Run<_>> = Box::new(Runner(noisy(5), 3));
    println!("{}", held.peek());
    println!("{}", held.run());
    println!("{}", run_boxed(Box::new(Runner(noisy(7), 4))));
    let dropped: Box<dyn Run<_>> = Box::new(Runner(noisy(9), 0));
    drop(dropped);
}

pub fn main() {
    objects();
    futures();
    entries();
    heaps();
    projections();
    iterated_impls();
    bounded_views();
    packed();
    boxes();
    println!("end");
}
