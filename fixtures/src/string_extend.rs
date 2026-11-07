//! A string extended by each of the standard library's `Extend` impls: `char`s, borrowed
//! `char`s, `&str`s, `String`s and boxed text, directly and through generic code.

fn extended_by<I: IntoIterator>(mut text: String, items: I) -> String
where
    String: Extend<I::Item>,
{
    text.extend(items);
    text
}

pub fn main() {
    let mut text = String::from("ab");
    text.extend(['c', 'd']);
    text.extend(&['e', 'f']);
    text.extend(["gh", "i"]);
    text.extend([String::from("jk"), String::from("l")]);
    text.extend([Box::<str>::from("mn")]);
    text.extend("xyz".chars().rev());
    println!("{text}");
    println!(
        "{}",
        extended_by(
            String::new(),
            "hello".chars().filter(|letter| *letter != 'l')
        )
    );
    println!("{}", extended_by(String::from("-"), vec!["a", "b", "c"]));
}
