//! What an iterator's items are gathered into beyond a collection: a shared or boxed slice, boxed
//! text, and a `Cow` of text or of a slice, which owns what it gathers, each by `collect` and by
//! a `FromIterator` handed to generic code.

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

fn gathered<C: FromIterator<A>, A>(items: Vec<A>) -> C {
    items.into_iter().collect()
}

pub fn main() {
    let shared: Rc<[u8]> = (1u8..4).collect();
    let atomic: Arc<[char]> = "ab".chars().collect();
    let boxed: Box<[u8]> = (0u8..2).collect();
    let text: Box<str> = "xy".chars().collect();
    let strs: Box<str> = ["p", "q"].into_iter().collect();
    let cow: Cow<str> = ['c', 'd'].into_iter().collect();
    let cow_strs: Cow<str> = ["e", "f"].into_iter().collect();
    let cow_slice: Cow<[u8]> = (5u8..9).filter(|value| value % 2 == 1).collect();
    println!("{shared:?} {atomic:?} {boxed:?} {text} {strs} {cow} {cow_strs} {cow_slice:?}");
    println!(
        "{} {} {}",
        matches!(cow, Cow::Owned(_)),
        matches!(cow_slice, Cow::Owned(_)),
        cow_slice.into_owned().capacity()
    );

    let generic_shared: Rc<[u8]> = gathered(vec![6u8]);
    let generic_boxed: Box<[u8]> = gathered(vec![7u8]);
    let generic_text: Box<str> = gathered(vec!['g']);
    let generic_cow: Cow<str> = gathered(vec![String::from("h")]);
    let generic_slice: Cow<[u8]> = gathered(vec![8u8]);
    let unit: () = gathered(vec![(), ()]);
    let joined: String = gathered(vec![Cow::Borrowed("j"), Cow::Owned(String::from("k"))]);
    let direct: String = vec![Box::<str>::from("l"), Box::<str>::from("m")]
        .into_iter()
        .collect();
    println!("{joined} {direct}");
    println!(
        "{generic_shared:?} {generic_boxed:?} {generic_text} {generic_cow} {generic_slice:?} {unit:?}"
    );
}
