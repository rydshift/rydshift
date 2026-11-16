//! Covers: fixtures::iterator_default_drops.
//! `Iterator`'s defaults drop each item they pass over, and `count` and `last` the iterator they
//! take: of an iterator of the crate's, called on it or through a bound, of one whose own
//! `count` or `fold` replaces the default, and of the standard library's handed to generic code.

use crate::kit::Tick;

/// Gives a `Tick` of each number from one to `end`.
struct Numbers {
    given: u8,
    end: u8,
}

fn numbers(end: u8) -> Numbers {
    Numbers { given: 0, end }
}

impl Iterator for Numbers {
    type Item = Tick;

    fn next(&mut self) -> Option<Tick> {
        if self.given == self.end {
            return None;
        }
        self.given += 1;
        Some(Tick(self.given))
    }
}

impl Drop for Numbers {
    fn drop(&mut self) {
        println!("drop numbers at {}", self.given);
    }
}

/// Counts what it has left without stepping.
struct Tally {
    left: usize,
}

impl Iterator for Tally {
    type Item = Tick;

    fn next(&mut self) -> Option<Tick> {
        self.left = self.left.checked_sub(1)?;
        Some(Tick(70))
    }

    fn count(self) -> usize {
        println!("tally counts {}", self.left);
        self.left
    }
}

impl Drop for Tally {
    fn drop(&mut self) {
        println!("drop tally at {}", self.left);
    }
}

/// An iterator whose own `fold` announces every consumer that dispatches through it.
struct Folded {
    left: u32,
}

impl Iterator for Folded {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        self.left = self.left.checked_sub(1)?;
        Some(())
    }

    #[expect(
        clippy::while_let_on_iterator,
        reason = "the impl's own `fold` steps its own `next`, which a `for` loop would not call"
    )]
    fn fold<Accumulated, Folder>(mut self, initial: Accumulated, mut folder: Folder) -> Accumulated
    where
        Folder: FnMut(Accumulated, Self::Item) -> Accumulated,
    {
        println!("own fold at {}", self.left);
        let mut accumulated = initial;
        while let Some(item) = self.next() {
            accumulated = folder(accumulated, item);
        }
        accumulated
    }
}

impl Drop for Folded {
    fn drop(&mut self) {
        println!("drop folded at {}", self.left);
    }
}

/// An item whose drop panics where it holds 2.
struct Fragile(u32);

impl Drop for Fragile {
    fn drop(&mut self) {
        println!("drop fragile {}", self.0);
        if self.0 == 2 {
            panic!("fragile 2 broke");
        }
    }
}

struct Fragiles {
    given: u32,
}

impl Iterator for Fragiles {
    type Item = Fragile;

    fn next(&mut self) -> Option<Fragile> {
        if self.given == 4 {
            return None;
        }
        self.given += 1;
        Some(Fragile(self.given))
    }
}

impl Drop for Fragiles {
    fn drop(&mut self) {
        println!("drop fragiles at {}", self.given);
    }
}

fn counted<I: Iterator>(items: I) -> usize {
    items.count()
}

fn lasted<I: Iterator>(items: I) -> Option<I::Item> {
    items.last()
}

fn nth_of<I: Iterator>(mut items: I, index: usize) -> Option<I::Item> {
    let found = items.nth(index);
    println!("nth taken");
    found
}

fn counted_all<J: IntoIterator>(items: J) -> usize {
    items.into_iter().count()
}

fn lasted_all<J: IntoIterator>(items: J) -> Option<J::Item> {
    items.into_iter().last()
}

fn folded<Items: Iterator<Item = ()>>(make: impl Fn() -> Items) {
    // `Map` folds through what it adapts, so the impl's own `fold` runs.
    let total: u32 = make().map(|()| 1).sum();
    let collected: () = make().collect();
    make().for_each(|()| println!("visit"));
    println!("sum {total} collect {collected:?} max {:?}", make().max());
}

fn ticked<Items: Iterator<Item = Tick>>(make: impl Fn() -> Items) {
    let total: u8 = make().map(|item| item.0).sum();
    let collected: Vec<Tick> = make().collect();
    println!("ticked sum {total} collected {}", collected.len());
}

fn held(item: Option<&Tick>) -> u8 {
    item.map_or(0, |item| item.0)
}

/// Counts down from where it starts, writing its own of each consumer generic code calls.
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }

    fn any<F: FnMut(u32) -> bool>(&mut self, _predicate: F) -> bool {
        println!("own any");
        true
    }

    fn all<F: FnMut(u32) -> bool>(&mut self, _predicate: F) -> bool {
        println!("own all");
        false
    }

    fn find<P: FnMut(&u32) -> bool>(&mut self, _predicate: P) -> Option<u32> {
        println!("own find");
        Some(41)
    }

    fn position<P: FnMut(u32) -> bool>(&mut self, _predicate: P) -> Option<usize> {
        println!("own position");
        Some(9)
    }

    fn find_map<B, F: FnMut(u32) -> Option<B>>(&mut self, mut mapper: F) -> Option<B> {
        println!("own find_map");
        mapper(100)
    }

    fn for_each<F: FnMut(u32)>(self, mut visitor: F) {
        println!("own for_each");
        visitor(7);
    }

    fn reduce<F: FnMut(u32, u32) -> u32>(self, mut reducer: F) -> Option<u32> {
        println!("own reduce");
        Some(reducer(2, 3))
    }

    fn max_by<F: FnMut(&u32, &u32) -> std::cmp::Ordering>(self, _compare: F) -> Option<u32> {
        println!("own max_by");
        Some(77)
    }
}

/// Calls each consumer through a bound, which the impl's own stands for.
fn consumed<I: Iterator<Item = u32>>(make: impl Fn() -> I) {
    println!("any {}", make().any(|item| item > 100));
    println!("all {}", make().all(|item| item < 100));
    println!("find {:?}", make().find(|item| *item == 1));
    println!("position {:?}", make().position(|item| item == 1));
    println!("find_map {:?}", make().find_map(|item| item.checked_sub(1)));
    make().for_each(|item| println!("visited {item}"));
    println!("reduce {:?}", make().reduce(|left, right| left * right));
    println!("max_by {:?}", make().max_by(|left, right| left.cmp(right)));
}

/// The impl's own consumers, called on its iterator and through a bound.
fn own_consumers() {
    println!("direct any {}", Countdown(3).any(|item| item > 100));
    consumed(|| Countdown(3));
    consumed(|| [5_u32, 6].into_iter());
}

pub fn main() {
    println!("counted {}", counted(numbers(3)));
    let last = lasted(numbers(3));
    println!("last {}", held(last.as_ref()));
    drop(last);
    let found = nth_of(numbers(4), 2);
    println!("nth {}", held(found.as_ref()));
    drop(found);
    println!("nth {}", held(nth_of(numbers(2), 5).as_ref()));
    println!("counted {}", numbers(3).count());
    let last = numbers(3).last();
    println!("last {}", held(last.as_ref()));
    drop(last);
    let mut direct = numbers(5);
    let found = direct.nth(1);
    println!("nth {}", held(found.as_ref()));
    drop(found);
    println!("next {}", held(direct.next().as_ref()));
    drop(direct);
    println!(
        "counted {} {}",
        Tally { left: 2 }.count(),
        counted(Tally { left: 3 })
    );
    println!("counted {}", counted(vec![Tick(11), Tick(12)].into_iter()));
    println!("counted {}", counted_all(vec![Tick(13), Tick(14)]));
    let last = lasted(vec![Tick(15), Tick(16)].into_iter());
    println!("last {}", held(last.as_ref()));
    drop(last);
    let last = lasted_all(vec![Tick(17), Tick(18)]);
    println!("last {}", held(last.as_ref()));
    drop(last);
    println!("counted {}", counted(Some(Tick(19)).into_iter()));
    println!("last {}", held(lasted(Some(Tick(20)).into_iter()).as_ref()));
    folded(|| Folded { left: 3 });
    ticked(|| numbers(3));
    println!("done");
    own_consumers();
}

pub fn panic_case_item_drop_in_generic_count() {
    println!("counted {}", counted(Fragiles { given: 0 }));
}

pub fn panic_case_item_drop_in_nth() {
    let mut fragiles = Fragiles { given: 0 };
    let found = fragiles.nth(3);
    println!("found {}", found.map_or(0, |fragile| fragile.0));
}
