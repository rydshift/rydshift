//! A `Cow` whose borrow keeps where what it borrows lies, handed to generic code over what a `Cow`
//! borrows: an impl of a trait for every `Cow` and a function generic over it, of slices, text and a
//! value, borrowed and owned, beside the addresses read of the same `Cow`s.

use std::borrow::Cow;
use std::fmt::Debug;
use std::ptr;

trait Described {
    fn described(&self) -> String;
}

impl<Borrowed: ?Sized + ToOwned + Debug> Described for Cow<'_, Borrowed> {
    fn described(&self) -> String {
        let kind = match self {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        };
        format!("{kind} {:?}", &**self)
    }
}

#[expect(
    clippy::ptr_arg,
    reason = "the helper reads what a `Cow` lends through the `Cow`"
)]
fn length<Borrowed: ?Sized + ToOwned + AsRef<[u32]>>(cow: &Cow<'_, Borrowed>) -> usize {
    (**cow).as_ref().len()
}

fn address<Held: ?Sized>(place: &Held) -> usize {
    ptr::from_ref(place).cast::<()>().addr()
}

#[expect(
    clippy::useless_vec,
    reason = "the case reads the addresses of a vector's elements, which lie in its buffer"
)]
pub fn main() {
    let numbers = vec![1u32, 2, 3];
    let borrowed: Cow<'_, [u32]> = Cow::Borrowed(&numbers[1..]);
    let owned: Cow<'_, [u32]> = Cow::Owned(vec![4, 5]);
    println!("{} {}", borrowed.described(), owned.described());
    println!("{} {}", length(&borrowed), length(&owned));
    println!(
        "{} {}",
        address(&*borrowed) - address(&numbers[0]),
        address(&*owned) == address(&owned[0])
    );
    let word = String::from("word");
    let text: Cow<'_, str> = Cow::Borrowed(&word[1..]);
    let number = 6u32;
    let value: Cow<'_, u32> = Cow::Borrowed(&number);
    println!("{} {}", text.described(), value.described());
}
