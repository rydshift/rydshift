//! A string extended by each of the standard library's `Extend` impls: `char`s, borrowed
//! `char`s, `&str`s, `String`s, boxed text and borrowed-or-owned text, directly and through
//! generic code.

use std::borrow::Cow;

fn extended_by<I: IntoIterator>(mut text: String, items: I) -> String
where
    String: Extend<I::Item>,
{
    text.extend(items);
    text
}

fn extended_tuple<C: Extend<(i32, char)>, I: IntoIterator<Item = (i32, char)>>(
    mut target: C,
    items: I,
) -> C {
    target.extend(items);
    target
}

pub fn main() {
    let mut text = String::from("ab");
    text.extend(['c', 'd']);
    text.extend(&['e', 'f']);
    text.extend(["gh", "i"]);
    text.extend([String::from("jk"), String::from("l")]);
    text.extend([Box::<str>::from("mn")]);
    text.extend([Cow::Borrowed("o"), Cow::Owned(String::from("p"))]);
    text.extend("xyz".chars().rev());
    println!("{text}");
    println!("{}", text.capacity() >= text.len());
    println!(
        "{}",
        extended_by(
            String::new(),
            "hello".chars().filter(|letter| *letter != 'l')
        )
    );
    println!("{}", extended_by(String::from("-"), vec!["a", "b", "c"]));
    println!(
        "{}",
        extended_by(
            String::from("+"),
            [Cow::Borrowed("d"), Cow::Owned(String::from("e"))]
        )
    );

    let mut pair = (Vec::new(), String::new());
    pair.extend([(1, 'a'), (2, 'b'), (3, 'c')]);
    println!("{:?} {}", pair.0, pair.1);
    let pair = extended_tuple((Vec::new(), String::new()), [(4, 'd'), (5, 'e')]);
    println!("{:?} {}", pair.0, pair.1);
}
