//! `Cow` of `str`: borrowed or owned, which a match and `from_utf8_lossy` tell apart; `to_mut`
//! owns a copy of what it borrows once, `into_owned` gives what it owns with its room and copies
//! what it borrows, and it compares with text of another type and dereferences in an option.
//! Text compares with a `String` by the impls of its own, a reference to it as well.

use std::borrow::Cow;

#[expect(
    clippy::ptr_arg,
    reason = "the fixture tells the variants of the `Cow` it borrows apart"
)]
fn kind(text: &Cow<'_, str>) -> &'static str {
    match text {
        Cow::Borrowed(_) => "borrowed",
        Cow::Owned(_) => "owned",
    }
}

fn room(text: Cow<'_, str>) -> usize {
    match text {
        Cow::Borrowed(borrowed) => borrowed.len(),
        Cow::Owned(owned) => owned.capacity(),
    }
}

pub fn main() {
    let clean = String::from_utf8_lossy(b"clean");
    let lossy = String::from_utf8_lossy(&[b'a', 0xFF, b'b']);
    println!(
        "{} {} {clean} {lossy} {clean:?} {lossy:?}",
        kind(&clean),
        kind(&lossy)
    );
    println!(
        "{}",
        matches!(String::from_utf8_lossy(b"\xff"), Cow::Owned(_))
    );
    let mut text: Cow<'_, str> = Cow::Borrowed("abc");
    println!(
        "{} {} {} {}",
        kind(&text),
        text.len(),
        text == "abc",
        "abc" == text
    );
    text.to_mut().push_str("def");
    println!("{} {text} {}", kind(&text), text.to_uppercase());
    let copied = text.clone();
    let named = String::from("abcdef");
    println!(
        "{} {} {} {}",
        kind(&copied),
        copied == text,
        copied == named,
        named == copied
    );
    let lent: &str = "abcdef";
    println!("{} {} {}", lent == named, *lent == named, named == lent);
    let owned: Cow<'_, str> = Cow::Owned(String::with_capacity(10));
    println!("{} {}", room(owned), room(Cow::Borrowed("xyz")));
    let maybe: Option<Cow<'_, str>> = Some(Cow::Borrowed("maybe"));
    let missing: Option<Cow<'_, str>> = None;
    println!("{:?} {:?}", maybe.as_deref(), missing.as_deref());
    let made: String = Cow::Borrowed("made").into_owned();
    println!("{made} {}", made.capacity());
    let from: Cow<'_, str> = Cow::from("from");
    let from_string: Cow<'_, str> = Cow::from(String::from("string"));
    let kept = String::from("kept");
    let from_borrowed: Cow<'_, str> = Cow::from(&kept);
    println!(
        "{} {} {} {from_borrowed}",
        kind(&from),
        kind(&from_string),
        kind(&from_borrowed)
    );
}
