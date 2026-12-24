//! Covers: fixtures_dependent::boxes_across.
//! Boxes another crate makes, takes, hands back, changes, opens and holds in a struct of its own, which
//! this one reads the addresses of and that one does not: each is the same box in both.

use std::ptr;

use fixtures_dependency::boxed::{
    Shelf, Tag, emptied, made, number, opened, passed, raised, shelf,
};

fn lies<Held>(boxed: &Held) -> usize {
    ptr::from_ref(boxed).addr()
}

pub fn main() {
    let boxed = number(4);
    let at = lies(&*boxed);
    let boxed = passed(boxed);
    println!("passed {boxed} {}", lies(&*boxed) == at);
    let mut own = Box::new(9_u64);
    let at = lies(&*own);
    raised(&mut own);
    println!("raised {own} {}", lies(&*own) == at);
    println!("opened {}", opened(own));
    let Shelf { number, label } = shelf(7);
    println!(
        "shelf {number} {label:?} {}",
        lies(&*number) != lies(&*boxed)
    );
    let kept = Shelf {
        number: boxed,
        label: Box::new(None),
    };
    println!("kept {kept:?} {}", *kept.number == 4);
    let copied = kept.clone();
    println!(
        "copied {copied:?} {}",
        lies(&*copied.number) == lies(&*kept.number)
    );
    let generic = made(12_u64);
    let at = lies(&*generic);
    let generic = passed(generic);
    println!("generic {} {}", lies(&*generic) == at, emptied(generic));
    let tag = made(Tag(3));
    let at = lies(&*tag);
    let again = tag;
    println!("tag {} {:?}", lies(&*again) == at, emptied(again));
}
