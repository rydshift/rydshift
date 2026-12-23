//! Covers: fixtures_addresses::owner_addresses.
//! `{:p}` of what owns what it points at: a box writes where its value lies, which a move of the
//! box leaves as it is, and an `Rc` or an `Arc` where its clones' value does. A pointer to a trait
//! object, a closure's included, writes its vtable beside that, and one to a slice or text its
//! length. A box of a value held by value lies where it is however it moves, and one of a
//! zero-sized value or closure at its alignment, the one address printed; of the rest only what
//! must hold of them. A box of a trait object of the standard library's writes where its value lies
//! and its type's vtable.

use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

struct Node {
    value: u32,
}

trait Valued {
    fn value(&self) -> u32;
}

impl Valued for Node {
    fn value(&self) -> u32 {
        self.value
    }
}

/// `text` with each address written as `0x_`.
fn erased(text: &str) -> String {
    let mut parts = text.split("0x");
    let mut made = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        made.push_str("0x_");
        made.push_str(part.trim_start_matches(|digit: char| digit.is_ascii_hexdigit()));
    }
    made
}

fn kept(node: Box<Node>) -> (String, Box<Node>) {
    (format!("{node:p}"), node)
}

fn boxes() {
    let first = Box::new(Node { value: 1 });
    let second = Box::new(Node { value: 1 });
    let before = format!("{first:p}");
    println!("{} {}", erased(&before), before == format!("{second:p}"));
    let (inside, mut moved) = kept(first);
    moved.value = 7;
    println!("{} {}", before == inside, before == format!("{moved:p}"));
    println!("{}", before == format!("{:p}", &raw const *moved));
    println!("{} {}", moved.value, second.value);

    let pinned: Pin<Box<Node>> = Box::pin(Node { value: 3 });
    println!("{} {}", erased(&format!("{pinned:p}")), pinned.value);
}

fn wide_boxes() {
    let object: Box<dyn Valued> = Box::new(Node { value: 4 });
    let text = format!("{object:p}");
    println!("{} {}", erased(&text), object.value());
    println!("{}", text == format!("{object:p}"));
    println!("{}", erased(&format!("{object:#p}")));
    let slice: Box<[u16]> = vec![1, 2, 3].into_boxed_slice();
    println!("{} {}", erased(&format!("{slice:p}")), slice.len());
}

fn counted() {
    let shared = Rc::new(Node { value: 5 });
    let other = Rc::new(Node { value: 5 });
    let clone = Rc::clone(&shared);
    println!("{}", format!("{shared:p}") == format!("{clone:p}"));
    println!("{}", format!("{shared:p}") == format!("{other:p}"));
    println!(
        "{} {}",
        erased(&format!("{shared:p}")),
        clone.value + other.value
    );

    let numbers = Arc::new(6u8);
    println!(
        "{}",
        format!("{numbers:p}") == format!("{:p}", numbers.clone())
    );
    println!(
        "{}",
        format!("{numbers:p}") == format!("{:p}", Arc::new(6u8))
    );

    let object: Rc<dyn Valued> = shared;
    let text = format!("{object:p}");
    println!(
        "{} {}",
        erased(&text),
        text == format!("{:p}", Rc::clone(&object))
    );
    println!("{}", object.value());
    let words: Rc<str> = Rc::from("naïve");
    println!("{}", erased(&format!("{words:p}")));
    let slice: Arc<[u8]> = Arc::from([1, 2, 3, 4]);
    println!("{}", erased(&format!("{slice:p}")));
    let base = 3u8;
    let called: Rc<dyn Fn() -> u8> = Rc::new(move || base);
    let text = format!("{called:p}");
    println!(
        "{} {} {}",
        erased(&text),
        text == format!("{:p}", Rc::clone(&called)),
        called()
    );
}

fn raw_objects() {
    let node = Node { value: 8 };
    let object: &dyn Valued = &node;
    let pointer: *const dyn Valued = object;
    println!(
        "{} {}",
        erased(&format!("{pointer:p}")),
        erased(&format!("{pointer:?}"))
    );
    println!("{}", format!("{pointer:p}") == format!("{object:p}"));
}

/// What holds nothing, which a box holds at no allocation.
struct Marker;

/// A box of a value held by value lies where it is however it moves, and one of a zero-sized
/// value or closure lies at its alignment.
fn values_and_closures() {
    let mut number = Box::new(5u8);
    let before = format!("{number:p}");
    *number += 1;
    let moved = number;
    println!(
        "values {} {} {} {}",
        before == format!("{moved:p}"),
        before == format!("{:p}", Box::new(5u8)),
        before == format!("{:p}", &raw const *moved),
        *moved
    );
    let first = Box::new(Marker);
    let second = Box::new(Marker);
    println!(
        "markers {first:p} {}",
        format!("{first:p}") == format!("{second:p}")
    );
    let quiet: Box<dyn Fn() -> u8> = Box::new(|| 1);
    let other: Box<dyn Fn() -> u8> = Box::new(|| 2);
    let base = *moved;
    let counting: Box<dyn Fn() -> u8> = Box::new(move || base);
    let shown = format!("{counting:p}");
    let kept = counting;
    // A vtable lies where the program was loaded, which differs from run to run.
    println!(
        "closures {} {} {} {} {}",
        format!("{quiet:p}").starts_with("Pointer { addr: 0x1, metadata: DynMetadata(0x"),
        format!("{quiet:p}") == format!("{other:p}"),
        shown == format!("{kept:p}"),
        shown == format!("{quiet:p}"),
        quiet() + other() + kept()
    );
}

/// Boxes of a trait object of the standard library's: each where its error lies, beside the
/// vtable of its type, which a move keeps.
fn errors() {
    let parsed: Box<dyn std::error::Error> = Box::new("x".parse::<u8>().unwrap_err());
    let other: Box<dyn std::error::Error> = Box::new("y".parse::<u8>().unwrap_err());
    let shown = format!("{parsed:p}");
    let moved = parsed;
    println!(
        "errors {} {} {moved}",
        shown == format!("{moved:p}"),
        shown == format!("{other:p}")
    );
}

pub fn main() {
    boxes();
    wide_boxes();
    counted();
    raw_objects();
    values_and_closures();
    errors();
}
