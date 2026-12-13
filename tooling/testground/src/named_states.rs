//! Types that are the names of their own states, as iterators from both ends, hashers and what a
//! trait of the program's takes a borrow of, and a pin of a pointer of the program's polled.

use std::future::Future;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// An iterator from both ends that is the name of its own state.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ends {
    Both,
    Front,
    Back,
    Neither,
}

impl Iterator for Ends {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        let (left, given) = match *self {
            Self::Both => (Self::Back, 'a'),
            Self::Front => (Self::Neither, 'a'),
            Self::Back => (Self::Neither, 'z'),
            Self::Neither => return None,
        };
        *self = left;
        Some(given)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = match self {
            Self::Both => 2,
            Self::Front | Self::Back => 1,
            Self::Neither => 0,
        };
        (left, Some(left))
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "`next` called on the iterator's own place"
    )]
    fn fold<A, F: FnMut(A, char) -> A>(mut self, first: A, mut folder: F) -> A {
        let mut folded = first;
        while let Some(item) = self.next() {
            folded = folder(folded, item);
        }
        folded
    }
}

impl DoubleEndedIterator for Ends {
    fn next_back(&mut self) -> Option<char> {
        let (left, given) = match *self {
            Self::Both => (Self::Front, 'z'),
            Self::Front => (Self::Neither, 'a'),
            Self::Back => (Self::Neither, 'z'),
            Self::Neither => return None,
        };
        *self = left;
        Some(given)
    }
}

impl ExactSizeIterator for Ends {}

/// A hasher that is the name of its own state.
#[derive(Clone, Copy, Debug)]
enum Parity {
    Even,
    Odd,
}

impl Hasher for Parity {
    fn finish(&self) -> u64 {
        match self {
            Self::Even => 0,
            Self::Odd => 1,
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            if byte % 2 == 1 {
                *self = match self {
                    Self::Even => Self::Odd,
                    Self::Odd => Self::Even,
                };
            }
        }
    }
}

/// What an iterator of the program's does besides, by a default and by its own.
trait Skipping: Iterator {
    fn skip_one(&mut self) -> Option<Self::Item> {
        self.next();
        self.next()
    }

    fn left(&self) -> usize {
        self.size_hint().0
    }

    fn restart(&mut self);
}

impl Skipping for Ends {
    fn restart(&mut self) {
        *self = Self::Both;
    }
}

struct Steps(u8);

impl Iterator for Steps {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        self.0 += 1;
        Some(char::from(b'0' + self.0))
    }
}

impl Skipping for Steps {
    fn restart(&mut self) {
        self.0 = 0;
    }
}

struct Holder<I>(I);

impl<I: Skipping<Item = char>> Holder<I> {
    fn skipped(&mut self) -> (Option<char>, usize) {
        (self.0.skip_one(), self.0.left())
    }

    fn restarted(&mut self) -> Option<char> {
        restart(&mut self.0);
        self.0.next()
    }
}

fn restart<I: Skipping>(items: &mut I) {
    items.restart();
}

/// A trait that takes a borrow of an iterator its parameter names.
trait Feed<I: Iterator> {
    fn feed(&mut self, items: &mut I) -> Option<I::Item>;

    fn feed_twice(&mut self, items: &mut I) -> Option<I::Item> {
        self.feed(items);
        self.feed(items)
    }
}

/// One that extends it, for an iterator from both ends.
trait FeedBack<I: DoubleEndedIterator>: Feed<I> {
    fn feed_back(&mut self, items: &mut I) -> (Option<I::Item>, Option<I::Item>);
}

impl<I: DoubleEndedIterator> FeedBack<I> for Counter
where
    Counter: Feed<I>,
{
    fn feed_back(&mut self, items: &mut I) -> (Option<I::Item>, Option<I::Item>) {
        (items.next_back(), self.feed(items))
    }
}

/// A trait object named by an iterator its trait is generic over, in generic code.
fn fed_dynamically<I: DoubleEndedIterator>(
    feeder: &mut dyn FeedBack<I>,
    items: &mut I,
) -> [Option<I::Item>; 3] {
    let (back, front) = feeder.feed_back(items);
    [back, front, feeder.feed(items)]
}

struct Counter(u32);

impl Feed<Ends> for Counter {
    fn feed(&mut self, items: &mut Ends) -> Option<char> {
        self.0 += 1;
        items.next()
    }
}

impl Feed<Steps> for Counter {
    fn feed(&mut self, items: &mut Steps) -> Option<char> {
        self.0 += 10;
        items.next()
    }
}

/// An item that says when it is dropped.
struct Loud(u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

/// A trait whose default drops what the iterator its parameter names gives.
trait Discard<I: DoubleEndedIterator> {
    fn taken(&mut self);

    fn discard(&mut self, items: &mut I) -> bool {
        items.next();
        items.next_back();
        self.taken();
        items.next().is_some()
    }
}

impl<I: DoubleEndedIterator> Discard<I> for Counter {
    fn taken(&mut self) {
        self.0 += 1;
    }
}

struct Discards;

impl Discard<std::vec::IntoIter<Loud>> for Discards {
    fn taken(&mut self) {
        println!("taken");
    }
}

fn discarded<I: DoubleEndedIterator, D: Discard<I>>(discards: &mut D, mut items: I) -> bool {
    discards.discard(&mut items)
}

/// What the items of an iterator make is dropped too.
fn nested<I: Iterator>(items: I) -> usize
where
    I::Item: IntoIterator,
{
    items
        .map(|inner| {
            let mut inner = inner.into_iter();
            inner.next();
            inner.count()
        })
        .sum()
}

fn fed<I: Iterator, F: Feed<I>>(feeder: &mut F, items: &mut I) -> Option<I::Item> {
    feeder.feed_twice(items);
    feeder.feed(items)
}

fn outer<I: DoubleEndedIterator + ExactSizeIterator>(items: &mut I) -> (Option<I::Item>, usize) {
    let last = items.next_back();
    (last, items.len())
}

fn hashed<H: Hasher>(hasher: &mut H, value: u32) -> u64 {
    value.hash(hasher);
    hasher.write_u8(3);
    hasher.finish()
}

struct Hashes<H>(H);

impl<H: Hasher> Hashes<H> {
    fn hash(&mut self, value: u32) -> (u64, u64) {
        let first = hashed(&mut self.0, value);
        value.hash(&mut self.0);
        (first, self.0.finish())
    }
}

/// A pointer of the program's to a future.
struct Pointer<F> {
    held: Box<F>,
    reached: u32,
}

impl<F> Deref for Pointer<F> {
    type Target = F;

    fn deref(&self) -> &F {
        &self.held
    }
}

impl<F> DerefMut for Pointer<F> {
    fn deref_mut(&mut self) -> &mut F {
        self.reached += 1;
        &mut self.held
    }
}

struct Counted {
    left: u8,
}

impl Future for Counted {
    type Output = u8;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u8> {
        if self.left == 0 {
            return Poll::Ready(9);
        }
        self.left -= 1;
        Poll::Pending
    }
}

fn polled<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
    Pin::new(future).poll(&mut Context::from_waker(Waker::noop()))
}

pub fn main() {
    let mut ends = Ends::Both;
    println!("{:?} {ends:?}", outer(&mut ends));
    let mut ends = Ends::Both;
    println!("{:?} {ends:?}", outer(&mut &mut ends));
    println!(
        "{:?}",
        ends.map(|item| item.to_ascii_uppercase())
            .collect::<String>()
    );

    let mut walked = Ends::Both.map(|item| item.to_ascii_uppercase());
    let first = walked.next();
    let mut copied = walked.clone();
    println!(
        "{first:?} {:?} {:?} {:?}",
        walked.next(),
        walked.next(),
        copied.next()
    );
    println!("{:?}", Ends::Both.rev().collect::<Vec<_>>());
    println!("{}", Ends::Both.fold(0, |count, _| count + 1));
    let boxed: Box<dyn Iterator<Item = char>> = Box::new(Ends::Both);
    println!("{:?}", boxed.collect::<String>());
    let mut boxed = Box::new(Ends::Both);
    println!("{:?} {boxed:?}", outer(&mut boxed));
    let by_ref = Ends::Both;
    let mut held = Holder(by_ref);
    println!("{:?} {:?} {:?}", held.skipped(), held.restarted(), held.0);
    let mut steps = Holder(Steps(0));
    println!(
        "{:?} {:?} {}",
        steps.skipped(),
        steps.restarted(),
        steps.0.0
    );

    let mut feeding = Ends::Both;
    let mut counter = Counter(0);
    println!(
        "{:?} {feeding:?} {}",
        fed(&mut counter, &mut feeding),
        counter.0
    );
    println!("{:?} {}", fed(&mut counter, &mut Steps(0)), counter.0);

    let mut objects: Vec<Box<dyn Feed<Ends>>> = vec![Box::new(Counter(1)), Box::new(Counter(2))];
    let mut feeding = Ends::Both;
    for object in &mut objects {
        println!("{:?} {feeding:?}", object.feed(&mut feeding));
        println!("{:?} {feeding:?}", object.feed_twice(&mut Ends::Both));
    }
    let mut back: Box<dyn FeedBack<Ends>> = Box::new(Counter(3));
    let mut feeding = Ends::Both;
    println!("{:?} {feeding:?}", back.feed_back(&mut feeding));
    println!("{:?}", fed_dynamically(&mut counter, &mut Ends::Both));

    let loud = |range: std::ops::Range<u8>| range.map(Loud).collect::<Vec<_>>();
    println!("{}", discarded(&mut Discards, loud(0..4).into_iter()));
    println!("{}", discarded(&mut counter, loud(4..7).into_iter()));
    println!("{}", discarded::<Ends, _>(&mut counter, Ends::Both));
    println!("{}", nested([loud(7..9), loud(9..10)].into_iter()));

    let mut parity = Parity::Even;
    println!("{} {parity:?}", hashed(&mut parity, 5));
    println!("{} {parity:?}", hashed(&mut &mut parity, 5));
    let mut hashes = Hashes(Parity::Odd);
    println!("{:?} {:?}", hashes.hash(1), hashes.0);
    let mut dynamic: Hashes<Box<dyn Hasher>> = Hashes(Box::new(Parity::Even));
    println!("{:?}", dynamic.hash(1));

    let mut pinned = Pin::new(Pointer {
        held: Box::new(Counted { left: 1 }),
        reached: 0,
    });
    println!(
        "{:?} {:?} {}",
        polled(&mut pinned),
        polled(&mut pinned),
        Pin::into_inner(pinned).reached
    );
    let mut boxed = Box::new(Counted { left: 1 });
    println!("{:?} {:?}", polled(&mut boxed), polled(&mut &mut boxed));
}
