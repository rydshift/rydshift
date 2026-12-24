//! References inside what a call hands to and is given by a crate that may be a published
//! translation, which holds each as the value it refers to where this crate keeps the place: each
//! reaches the other side as that side holds it.

use std::borrow::Cow;

use fixtures_dependency_base::references::{
    kept, listed, ordered, quietly, retitled, shortest, sized, split,
};

pub fn main() {
    let text = "Emma Persuasion Lady Susan";
    let mut titles: Vec<&str> = text.split(' ').collect();
    println!("{}", titles[1].as_ptr().addr() - text.as_ptr().addr());
    println!("{} {:?}", listed(&titles), shortest(titles.clone()));
    println!("{:?} {:?}", split(text, ' '), split("Emma", ' '));
    println!("{:?}", sized(&titles));
    ordered(&mut titles, Some("Sanditon"));
    println!("{titles:?}");
    println!(
        "{} {}",
        quietly(Cow::Borrowed(text)),
        quietly(Cow::Borrowed("quiet"))
    );
    println!("{:?}", retitled(&titles, |title| &title[..2]));
    println!(
        "{}",
        kept(&titles, &|title| title.is_some_and(|title| title.len() > 4))
    );
}
