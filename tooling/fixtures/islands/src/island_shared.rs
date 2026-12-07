//! `Rc`s and `Arc`s across an island's boundary, one allocation the program and the island
//! share: moved to the island and lent to it, given back and passed through, counted on both
//! sides, changed through `get_mut` and taken by `try_unwrap` where the side holds the one
//! reference, upgraded from a weak reference while the other side holds a strong one; of text,
//! of a slice, of a struct, in a vector of options, and in a struct lent by reference; and shown
//! by reference, where the side that reads it holds none of it.

use std::rc::Rc;
use std::sync::{Arc, Weak};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

/// What a linked crate's error holds: text it shares.
#[derive(Debug)]
struct Labelled {
    label: Arc<str>,
    line: u32,
}

fn counted(shared: Arc<String>) -> usize {
    set_aside!();
    let count = Arc::strong_count(&shared);
    println!("the island holds {:?}, counted {count}", shared);
    count
}

fn counted_lent(shared: &Rc<str>) -> (usize, usize) {
    set_aside!();
    let clone = Rc::clone(shared);
    let counts = (Rc::strong_count(shared), Rc::weak_count(&clone));
    drop(clone);
    counts
}

fn passed(shared: Arc<Point>) -> Arc<Point> {
    set_aside!();
    println!("passed through {} references", Arc::strong_count(&shared));
    shared
}

fn twice(x: i32, y: i32) -> (Arc<Point>, Arc<Point>) {
    set_aside!();
    let made = Arc::new(Point { x, y });
    (Arc::clone(&made), made)
}

fn moved_over(mut shared: Arc<Point>) -> Arc<Point> {
    set_aside!();
    match Arc::get_mut(&mut shared) {
        Some(point) => {
            point.x += 100;
            println!("the island changed the one reference");
        }
        None => println!("the island shares it, and changes nothing"),
    }
    shared
}

fn unwrapped(shared: Arc<Point>) -> Option<Point> {
    set_aside!();
    Arc::try_unwrap(shared).ok()
}

fn dropped(shared: Arc<Point>) {
    set_aside!();
    println!("the island drops one of {}", Arc::strong_count(&shared));
}

/// The counts of the allocations held in a vector, some slots empty, which the island then drops.
fn counted_held(counts: Vec<Option<Rc<u8>>>) -> (usize, u32) {
    set_aside!();
    let strong = counts
        .first()
        .and_then(Option::as_ref)
        .map_or(0, Rc::strong_count);
    (
        strong,
        counts.iter().flatten().map(|held| u32::from(**held)).sum(),
    )
}

fn summed(numbers: Rc<[u32]>) -> u32 {
    set_aside!();
    numbers.iter().sum::<u32>() + u32::try_from(Rc::strong_count(&numbers)).unwrap_or(0)
}

fn label_of(labelled: &Labelled) -> String {
    set_aside!();
    format!(
        "{} at {} held {} times",
        labelled.label,
        labelled.line,
        Arc::strong_count(&labelled.label)
    )
}

fn labelled(text: &str, line: u32) -> Labelled {
    set_aside!();
    Labelled {
        label: Arc::from(text),
        line,
    }
}

/// What a generic island function reads of a source of the program's, by reference.
pub trait Source {
    fn current(&self) -> &Rc<u32>;
    fn seen(&self, value: &Rc<u32>) -> usize;
}

struct Holder(Rc<u32>);

impl Source for Holder {
    fn current(&self) -> &Rc<u32> {
        &self.0
    }

    fn seen(&self, value: &Rc<u32>) -> usize {
        let clone = Rc::clone(value);
        let count = Rc::strong_count(value);
        drop(clone);
        count * 10 + Rc::weak_count(value) + usize::try_from(*self.0).unwrap_or(0)
    }
}

fn through<S: Source>(source: &S) -> (u32, usize, usize) {
    set_aside!();
    let current = Rc::clone(source.current());
    let made = Rc::new(9);
    let weak = Rc::downgrade(&made);
    let seen = source.seen(&made);
    drop(weak);
    (*current + *made, Rc::strong_count(&current), seen)
}

fn first_listed(values: &[Arc<u32>]) -> Option<&Arc<u32>> {
    set_aside!();
    values.first()
}

/// A value that stays in the island, holding an allocation the program holds none of.
pub struct Shelf {
    held: Rc<u32>,
    marker: *const u8,
}

fn shelved(value: u32) -> Shelf {
    set_aside!();
    Shelf {
        held: Rc::new(value),
        marker: std::ptr::null(),
    }
}

fn on_shelf(shelf: &Shelf) -> &Rc<u32> {
    set_aside!();
    let _ = shelf.marker.is_null();
    &shelf.held
}

pub fn main() {
    let shared = Arc::new("shared".to_owned());
    let kept = Arc::clone(&shared);
    println!("counted: {}", counted(shared));
    println!("after: {}", Arc::strong_count(&kept));
    println!("counted alone: {}", counted(kept));

    let text: Rc<str> = Rc::from("lent text");
    let weak = Rc::downgrade(&text);
    println!("counted lent: {:?}", counted_lent(&text));
    println!(
        "after lending: {} {} {}",
        Rc::strong_count(&text),
        Rc::weak_count(&text),
        weak.upgrade().is_some()
    );

    let one = Rc::new(5_u8);
    let held = vec![Some(Rc::clone(&one)), None, Some(Rc::clone(&one))];
    println!(
        "counted held: {:?} {}",
        counted_held(held),
        Rc::strong_count(&one)
    );

    let point = Arc::new(Point { x: 1, y: 2 });
    let back = passed(Arc::clone(&point));
    println!(
        "same allocation: {} counted {}",
        Arc::ptr_eq(&point, &back),
        Arc::strong_count(&point)
    );
    drop(back);

    let (first, second) = twice(3, 4);
    println!(
        "given twice: {:?} {} {}",
        first,
        Arc::ptr_eq(&first, &second),
        Arc::strong_count(&first)
    );
    drop(second);

    let shared_point = moved_over(Arc::clone(&point));
    println!("while shared: {:?}", shared_point);
    drop(shared_point);
    let alone = moved_over(point);
    println!(
        "moved alone: {:?} counted {}",
        alone,
        Arc::strong_count(&alone)
    );

    let mut alone = alone;
    if let Some(changed) = Arc::get_mut(&mut alone) {
        changed.y = -1;
    }
    let again = passed(alone);
    println!("changed by the program: {:?}", again);

    let kept = Arc::clone(&again);
    println!("unwrapped while kept: {:?}", unwrapped(Arc::clone(&again)));
    drop(kept);
    println!("unwrapped alone: {:?}", unwrapped(again));

    let watched = Arc::new(Point { x: 7, y: 8 });
    let weak: Weak<Point> = Arc::downgrade(&watched);
    let returned = passed(watched);
    println!("upgraded while the program holds it: {:?}", weak.upgrade());
    dropped(returned);
    println!("upgraded once dropped: {:?}", weak.upgrade());
    println!("weak counts: {} {}", weak.strong_count(), weak.weak_count());

    let numbers: Rc<[u32]> = Rc::from(vec![1, 2, 3]);
    println!("summed: {}", summed(Rc::clone(&numbers)));
    println!("numbers: {:?} {}", numbers, Rc::strong_count(&numbers));

    let label = labelled("an error", 12);
    let held = Arc::clone(&label.label);
    println!("label: {}", label_of(&label));
    println!("label after: {} {}", Arc::strong_count(&held), label.line);
    drop(label);
    println!("label alone: {}", Arc::strong_count(&held));
    let holder = Holder(Rc::new(5));
    let watcher = Rc::downgrade(&holder.0);
    println!("through: {:?}", through(&holder));
    println!(
        "holder after: {} {}",
        Rc::strong_count(&holder.0),
        watcher.weak_count()
    );

    let listed = [Arc::new(2), Arc::new(3)];
    if let Some(found) = first_listed(&listed) {
        let taken = Arc::clone(found);
        println!(
            "first listed: {} {} {}",
            found,
            Arc::strong_count(found),
            listed.first().is_some_and(|own| Arc::ptr_eq(own, &taken))
        );
    }
    println!(
        "listed after: {:?}",
        listed.iter().map(Arc::strong_count).collect::<Vec<_>>()
    );

    let shelf = shelved(4);
    let taken = Rc::clone(on_shelf(&shelf));
    println!("shelved: {} {}", taken, Rc::strong_count(on_shelf(&shelf)));
    drop(taken);
    let weak_shelf = Rc::downgrade(on_shelf(&shelf));
    println!(
        "shelved alone: {} {}",
        Rc::strong_count(on_shelf(&shelf)),
        Rc::weak_count(on_shelf(&shelf))
    );
    drop(shelf);
    println!(
        "shelf dropped: {} {} {}",
        weak_shelf.upgrade().is_none(),
        weak_shelf.strong_count(),
        weak_shelf.weak_count()
    );
}
