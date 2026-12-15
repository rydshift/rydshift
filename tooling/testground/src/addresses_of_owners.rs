//! Covers: fixtures::owner_addresses.
//! `{:p}` of what owns what it points at: a box writes where its value lies, which a move of the
//! box leaves as it is, and an `Rc` or an `Arc` where its clones' value does. A pointer to a trait
//! object writes its vtable beside that, and one to a slice or text its length. No address is
//! printed: only what must hold of them.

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

pub fn main() {
    boxes();
    wide_boxes();
    counted();
    raw_objects();
}
