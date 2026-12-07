//! Generic island functions bound by a function trait, called with the program's closures and
//! functions. In the island each is a proxy that implements `FnOnce`, `FnMut` or `Fn` by calling
//! the program's function with the arguments the island passes, one by one, and hands back what
//! it gives: a closure keeps its state across calls, one taking a reference is lent what the
//! island holds, one called once is moved into its call, one the island drops is dropped by the
//! program, and the program's panic unwinds through the island as its own. A value the island
//! hands the program, as an iterator a visitor of the program's walks, takes the program's
//! closure in a method that calls one for each value, as `Iterator::position` does. A closure
//! of the island's that the program calls, as an iterator of the program's does in its own
//! `for_each`, is a value of the island's that implements the function trait in the program,
//! and the program's values of the island function's types it takes, owned or borrowed, are the
//! island's values of those types, which it may keep past the call and give back. One the
//! program lends a value built around such a type, as `max_by_key` lends an option of one, takes
//! it as the island's too.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// A value that says when it is dropped.
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn applied<Step: FnMut(u32) -> u32>(mut step: Step, start: u32) -> u32 {
    set_aside!();
    let once = step(start);
    step(once)
}

fn measured<Measure: Fn(&str) -> usize>(measure: Measure, words: &[&str]) -> Vec<usize> {
    set_aside!();
    words.iter().map(|word| measure(word)).collect()
}

fn finished<Finish: FnOnce(String) -> String>(finish: Finish) -> String {
    set_aside!();
    finish(String::from("begun"))
}

fn made_twice<Make: Fn() -> u32>(make: Make) -> (u32, u32) {
    set_aside!();
    let first = make();
    let second = make();
    drop(make);
    println!("the island let go of the maker");
    (first, second)
}

/// What walks the values the island hands it.
pub trait Visitor {
    fn visit<Items: Iterator<Item = u32>>(&mut self, items: Items) -> String;
}

/// A visitor that finds the first value over its bound, and then sums what is left.
struct Finder {
    over: u32,
}

impl Visitor for Finder {
    fn visit<Items: Iterator<Item = u32>>(&mut self, mut items: Items) -> String {
        let over = self.over;
        let found = items.position(|item| item > over);
        let any_even = items.any(|item| item % 2 == 0);
        let mut seen = Vec::new();
        items.for_each(|item| seen.push(item));
        format!("found {found:?}, any even {any_even}, rest {seen:?}")
    }
}

fn visited<Visiting: Visitor>(visitor: &mut Visiting) -> String {
    set_aside!();
    visitor.visit(vec![1, 2, 5, 6, 7, 9].into_iter())
}

/// The program's iterator of references, which walks itself in its own `for_each`.
struct Shelf<'items> {
    items: std::slice::Iter<'items, Loud>,
}

impl<'items> Iterator for Shelf<'items> {
    type Item = &'items Loud;

    fn next(&mut self) -> Option<&'items Loud> {
        self.items.next()
    }

    fn for_each<Each: FnMut(&'items Loud)>(self, mut each: Each) {
        println!("the shelf walks itself");
        for item in self.items {
            each(item);
        }
    }
}

/// Walks the program's iterator with a closure of the island's, which the program's
/// `for_each` calls with each reference it holds.
fn shelved<'items, Walking: Iterator<Item = &'items Loud>>(walking: Walking) -> Vec<&'static str> {
    set_aside!();
    let mut seen = Vec::new();
    walking.for_each(|loud| seen.push(loud.0));
    seen
}

/// What the island reads of a value of the program's.
pub trait Named {
    fn name(&self) -> String;
}

impl Named for Loud {
    fn name(&self) -> String {
        self.0.to_owned()
    }
}

/// The program's iterator of its own values, which walks itself in its own `for_each`.
struct Roll {
    items: std::vec::IntoIter<Loud>,
}

impl Iterator for Roll {
    type Item = Loud;

    fn next(&mut self) -> Option<Loud> {
        self.items.next()
    }

    fn for_each<Each: FnMut(Loud)>(self, mut each: Each) {
        println!("the roll walks itself");
        for item in self.items {
            each(item);
        }
    }
}

/// Names each value the program's `for_each` gives a closure of the island's, which drops it.
fn rolled<Element: Named, Walking: Iterator<Item = Element>>(walking: Walking) -> Vec<String> {
    set_aside!();
    let mut seen = Vec::new();
    walking.for_each(|element| seen.push(element.name()));
    seen
}

/// Keeps the last value the program's `for_each` gives, past its call, and gives it back.
fn last_rolled<Element: Named, Walking: Iterator<Item = Element>>(
    walking: Walking,
) -> Option<Element> {
    set_aside!();
    let mut last = None;
    walking.for_each(|element| last = Some(element));
    last
}

/// The longest named value, compared by a closure of the island's the program lends each pair.
fn longest<Element: Named, Walking: Iterator<Item = Element>>(walking: Walking) -> Option<Element> {
    set_aside!();
    walking.max_by(|left, right| left.name().len().cmp(&right.name().len()))
}

/// The program's iterator of options of its values, which finds its own greatest.
struct Maybes {
    items: std::vec::IntoIter<Option<Loud>>,
}

impl Iterator for Maybes {
    type Item = Option<Loud>;

    fn next(&mut self) -> Option<Option<Loud>> {
        self.items.next()
    }

    fn max_by_key<Key: Ord, Keyed: FnMut(&Option<Loud>) -> Key>(
        self,
        keyed: Keyed,
    ) -> Option<Option<Loud>> {
        println!("the maybes find their own greatest");
        self.items.max_by_key(keyed)
    }
}

/// The longest named value among options of them, keyed by a closure of the island's the
/// program lends each option.
fn longest_named<Element: Named, Walking: Iterator<Item = Option<Element>>>(
    walking: Walking,
) -> Option<Option<Element>> {
    set_aside!();
    walking.max_by_key(|item| item.as_ref().map_or(0, |element| element.name().len()))
}

fn twice(value: u32) -> u32 {
    value * 2
}

pub fn main() {
    let mut calls = 0;
    let stepped = applied(
        |value| {
            calls += 1;
            value + 10
        },
        1,
    );
    println!("stepped {stepped} in {calls} calls");
    println!("doubled {}", applied(twice, 3));
    let suffix = String::from("!");
    println!(
        "{:?}",
        measured(|word| word.len() + suffix.len(), &["one", "three"])
    );
    let owned = String::from("owned");
    println!("{}", finished(move |begun| format!("{begun}, {owned}")));
    let loud = Loud("maker");
    let made = made_twice(move || loud.0.len() as u32);
    println!("made {made:?}");
    let mut finder = Finder { over: 4 };
    println!("{}", visited(&mut finder));
    let shelf = [Loud("first"), Loud("second")];
    println!(
        "shelved {:?}",
        shelved(Shelf {
            items: shelf.iter()
        })
    );
    let roll = |names: &[&'static str]| Roll {
        items: names
            .iter()
            .map(|name| Loud(name))
            .collect::<Vec<Loud>>()
            .into_iter(),
    };
    println!("rolled {:?}", rolled(roll(&["one", "two"])));
    println!(
        "last {:?}",
        last_rolled(roll(&["first", "last"])).map(|loud| loud.name())
    );
    println!(
        "longest {:?}",
        longest(roll(&["a", "three", "two"])).map(|loud| loud.name())
    );
    let maybes = Maybes {
        items: vec![
            Some(Loud("short")),
            None,
            Some(Loud("longest")),
            Some(Loud("mid")),
        ]
        .into_iter(),
    };
    println!(
        "longest named {:?}",
        longest_named(maybes).map(|item| item.map(|loud| loud.name()))
    );
}

pub fn panic_case_program_panics_in_a_proxied_closure() {
    applied(
        |value| value.checked_mul(u32::MAX).expect("the step overflows"),
        2,
    );
}
