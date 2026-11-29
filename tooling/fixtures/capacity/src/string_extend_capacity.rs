//! A string's capacity as each `Extend` impl grows it: `char`s reserve the iterator's lower
//! bound first, `&str`s and `String`s push each in turn.

fn extended_by<I: IntoIterator>(mut text: String, items: I) -> String
where
    String: Extend<I::Item>,
{
    text.extend(items);
    text
}

pub fn main() {
    let mut text = String::new();
    text.extend(['a'; 20]);
    println!("chars {} {}", text.len(), text.capacity());
    let mut filtered = String::new();
    filtered.extend("abcdefghijklmnopqrstu".chars().filter(|_| true));
    println!("filtered {} {}", filtered.len(), filtered.capacity());
    let mut strs = String::with_capacity(3);
    strs.extend(["abcd", "efghijklm", "n"]);
    println!("strs {} {}", strs.len(), strs.capacity());
    let mut strings = String::from("x");
    strings.extend([String::from("0123456789"), String::from("abc")]);
    println!("strings {} {}", strings.len(), strings.capacity());
    let generic = extended_by(String::with_capacity(5), "abcdefgh".chars());
    println!("generic {} {}", generic.len(), generic.capacity());
}
