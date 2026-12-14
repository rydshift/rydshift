//! An iterator stepped through a borrow of a borrow of it, which Rust's `impl Iterator for &mut I`
//! forwards twice: its `nth`, `nth_back`, `len` and `size_hint`, folds, adapters, `for` loops and
//! generic code that borrows again what it is lent; of a struct, an enum of names alone, a range,
//! a vector's iterator, a box and a trait object, each left where the borrow stopped and dropped
//! once, by its owner.

struct Countdown {
    high: u32,
    low: u32,
}

impl Countdown {
    fn from(high: u32) -> Self {
        Countdown { high, low: 0 }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.high == self.low {
            return None;
        }
        self.high -= 1;
        Some(self.high)
    }

    fn nth(&mut self, count: usize) -> Option<u32> {
        println!("nth {count}");
        for _ in 0..count {
            self.next()?;
        }
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.high - self.low) as usize;
        (left, Some(left))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.high == self.low {
            return None;
        }
        self.low += 1;
        Some(self.low - 1)
    }

    fn nth_back(&mut self, count: usize) -> Option<u32> {
        println!("nth_back {count}");
        for _ in 0..count {
            self.next_back()?;
        }
        self.next_back()
    }
}

impl ExactSizeIterator for Countdown {}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop {}..{}", self.low, self.high);
    }
}

#[derive(Debug, Clone, Copy)]
enum Light {
    Red,
    Amber,
    Green,
}

impl Iterator for Light {
    type Item = &'static str;

    fn next(&mut self) -> Option<&'static str> {
        match self {
            Light::Red => {
                *self = Light::Amber;
                Some("red")
            }
            Light::Amber => {
                *self = Light::Green;
                Some("amber")
            }
            Light::Green => None,
        }
    }
}

fn folded<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    iterator.fold(0, |sum, item| sum * 10 + item)
}

fn skipped<I: Iterator<Item = u32>>(mut iterator: I) -> Option<u32> {
    iterator.next();
    iterator.nth(1)
}

fn stepped<I: Iterator<Item = u32>>(iterator: &mut I) -> (Option<u32>, Option<u32>) {
    (iterator.next(), iterator.nth(1))
}

fn backwards<I>(mut iterator: I) -> (usize, Option<u32>, Vec<u32>)
where
    I: DoubleEndedIterator<Item = u32> + ExactSizeIterator,
{
    let length = iterator.len();
    let back = iterator.nth_back(1);
    (length, back, iterator.rev().collect())
}

fn listed<I: Iterator>(iterator: I) -> Vec<I::Item> {
    iterator.collect()
}

fn twice<I: Iterator<Item = u32>>(iterator: &mut I) -> u32 {
    let mut borrowed = iterator;
    folded(&mut borrowed)
}

fn looped<I: Iterator<Item = u32>>(iterator: &mut I) {
    let mut borrowed = iterator;
    for item in &mut borrowed {
        print!("{item} ");
    }
    println!();
}

fn nexted<I: Iterator<Item = u32>>(iterator: &mut I) -> Option<u32> {
    let mut borrowed = iterator;
    Iterator::next(&mut &mut borrowed)
}

fn thrice<I: Iterator<Item = u32>>(iterator: &mut I) -> u32 {
    let mut one = iterator;
    let mut two = &mut one;
    folded(&mut two)
}

fn structs() {
    let mut source = Countdown::from(6);
    let mut borrowed = &mut source;
    println!("{:?}", skipped(&mut borrowed));
    println!("{}", folded(&mut borrowed));
    println!("{:?}", source.next());
    let mut source = Countdown::from(6);
    let mut borrowed = &mut source;
    println!("{:?} {:?}", backwards(&mut borrowed), borrowed.next());
    let mut source = Countdown::from(4);
    let mut borrowed = &mut source;
    let mut again = &mut borrowed;
    println!("{}", folded(&mut again));
    println!("{}", twice(&mut Countdown::from(4)));
    looped(&mut Countdown::from(3));
    println!("{:?}", nexted(&mut Countdown::from(3)));
    println!("{}", thrice(&mut Countdown::from(5)));
    let mut source = Countdown::from(4);
    let mut borrowed = &mut source;
    for item in &mut borrowed {
        if item == 2 {
            break;
        }
    }
    println!("{:?}", listed((&mut borrowed).map(|item| item * 2)));
}

fn values() {
    let mut light = Light::Red;
    let mut borrowed = &mut light;
    println!("{:?}", borrowed.next());
    println!("{:?} {light:?}", listed(&mut borrowed));
    let mut items = vec![1, 2, 3, 4].into_iter();
    let mut borrowed = &mut items;
    println!("{:?} {}", skipped(&mut borrowed), folded(&mut borrowed));
    let mut items = vec![1, 2, 3, 4].into_iter();
    let mut borrowed = &mut items;
    println!("{:?}", backwards(&mut borrowed));
    println!("{}", twice(&mut (1..4)));
    let mut range = 0..5;
    let mut borrowed = &mut range;
    println!("{:?} {range:?}", stepped(&mut borrowed));
}

fn boxes() {
    let mut held = Box::new(Countdown::from(7));
    println!("{:?}", stepped(&mut held));
    println!("{:?} {:?}", stepped(&mut &mut held), held.size_hint());
    let mut held = Box::new(Countdown::from(5));
    println!("{:?} {}", backwards(&mut held), held.len());
    let mut held = Box::new(Countdown::from(5));
    println!("{:?} {}", backwards(&mut &mut held), held.len());
    let mut adapted = Box::new([1, 2, 3].iter().map(|item| item * 2));
    println!("{:?}", backwards(&mut adapted));
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what the fixture hands over"
)]
fn objects() {
    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(Countdown::from(3));
    println!("{}", folded(&mut boxed));
    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(Countdown::from(3));
    println!("{}", folded(&mut *boxed));
    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(Countdown::from(3));
    let mut borrowed = &mut *boxed;
    println!("{}", folded(&mut borrowed));
    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(Countdown::from(3));
    let mut borrowed = &mut boxed;
    println!("{}", folded(&mut borrowed));
    let mut source = Countdown::from(4);
    let mut lent: &mut dyn DoubleEndedIterator<Item = u32> = &mut source;
    println!("{:?}", listed((&mut lent).rev().take(2)));
    println!("{}", folded(&mut lent));
}

pub fn main() {
    structs();
    values();
    boxes();
    objects();
}
