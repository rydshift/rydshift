//! The size and alignment of what trait objects of the standard library's traits were made of,
//! read through the object behind a reference and a box, and in generic code that takes the
//! object unsized: a `Display`, a `Debug` and a `LowerHex` object, a comparison, a view, a
//! dereference and an index, a `fmt::Write`, an `io::Write` and a `Hasher`, an error of its own
//! and the standard library's error of text, an `Any` and a compound assignment, errors boxed by
//! `?`, `into` and `From`, errors of text boxed of a `str` and a `Cow` by `?`, `into`, `From`, a
//! bound and `io::Error`, and the payloads of `panic_any` and of a panic's message, caught.

use std::any::Any;
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::fmt::{self, Debug, Display, LowerHex};
use std::hash::Hasher;
use std::mem::{align_of_val, size_of_val};
use std::ops::{AddAssign, Deref, Index};

/// An error of its own, as large as the code and the line it holds.
#[derive(Debug)]
struct Failure(u32, u16);

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "failure {} at {}", self.0, self.1)
    }
}

impl Error for Failure {}

fn measured<T: ?Sized>(value: &T) -> (usize, usize) {
    (size_of_val(value), align_of_val(value))
}

fn formatting() {
    let shown: Box<dyn Display> = Box::new(7_u64);
    println!(
        "{} {} {}",
        size_of_val(&*shown),
        align_of_val(&*shown),
        shown
    );
    let listed: &dyn Debug = &[1_u16, 2, 3];
    println!("{:?} {:?}", measured(listed), listed);
    let hex: &dyn LowerHex = &255_u16;
    println!("{:?} {:x}", measured(hex), hex);
}

fn comparisons_and_views() {
    let compared: Box<dyn PartialEq<u8>> = Box::new(4_u8);
    println!("{:?} {}", measured(&*compared), *compared == 4);
    let text: &dyn AsRef<str> = &String::from("viewed");
    println!("{:?} {}", measured(text), text.as_ref());
    let pointed: &dyn Deref<Target = u8> = &Box::new(9_u8);
    println!("{:?} {}", measured(pointed), **pointed);
    let indexed: &dyn Index<usize, Output = u8> = &[1_u8, 2, 3, 4, 5];
    println!("{:?} {}", measured(indexed), indexed[2]);
}

fn writers_and_hashers() {
    let mut text = String::new();
    let written: &mut dyn fmt::Write = &mut text;
    println!("{:?} {:?}", measured(written), written.write_str("w"));
    let mut bytes: Vec<u8> = Vec::new();
    let sink: &mut dyn std::io::Write = &mut bytes;
    println!("{:?} {:?}", measured(sink), sink.write(&[1, 2]).ok());
    let mut plain = DefaultHasher::new();
    let hasher: &mut dyn Hasher = &mut plain;
    hasher.write_u8(1);
    println!("{:?}", measured(hasher));
}

fn errors_and_any() {
    let failure: Box<dyn Error> = Box::new(Failure(3, 4));
    println!("{:?} {}", measured(&*failure), failure);
    let text: Box<dyn Error> = String::from("text").into();
    println!("{} {} {}", size_of_val(&*text), align_of_val(&*text), text);
    let any: Box<dyn Any> = Box::new(5_u32);
    println!("{:?} {}", measured(&*any), any.is::<u32>());
    let mut total = 1_u8;
    let added: &mut dyn AddAssign<u8> = &mut total;
    *added += 2;
    println!("{:?}", measured(added));
    println!("{total}");
}

fn failing(code: u32) -> Result<u8, Failure> {
    if code > 2 {
        Err(Failure(code, 9))
    } else {
        Ok(1)
    }
}

fn converted(code: u32) -> Result<u8, Box<dyn Error>> {
    let value = failing(code)?;
    Ok(value)
}

fn conversions() {
    if let Err(converted) = converted(5) {
        println!("{:?} {}", measured(&*converted), converted);
    }
    let into: Box<dyn Error + Send + Sync> = Failure(6, 7).into();
    println!("{} {} {}", size_of_val(&*into), align_of_val(&*into), into);
    let from: Box<dyn Error> = Box::from(Failure(1, 2));
    println!("{:?} {}", measured(&*from), from);
    // A payload of a value of its own, caught and measured, with no hook to report it.
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| std::panic::panic_any(Failure(8, 1)));
    drop(std::panic::take_hook());
    let Err(payload) = caught;
    println!("{:?} {}", measured(&*payload), payload.is::<Failure>());
    // A panic's message is its payload: a `&'static str` of a literal, a `String` of a template.
    std::panic::set_hook(Box::new(|_| {}));
    let literal = std::panic::catch_unwind(|| panic!("plain"));
    let formatted = std::panic::catch_unwind(|| panic!("formatted {}", 3));
    drop(std::panic::take_hook());
    let Err(literal) = literal;
    println!(
        "{} {} {:?}",
        size_of_val(&*literal),
        align_of_val(&*literal),
        literal.downcast_ref::<&str>()
    );
    let Err(formatted) = formatted;
    println!(
        "{:?} {:?}",
        measured(&*formatted),
        formatted.downcast_ref::<String>()
    );
}

fn boxed<E: Into<Box<dyn Error>>>(error: E) -> Box<dyn Error> {
    error.into()
}

fn questioned(text: Cow<'static, str>) -> Result<u8, Box<dyn Error>> {
    let value: u8 = Err(text)?;
    Ok(value)
}

/// The standard library's error of text is as large as the `String` it holds, whatever text it
/// was made of.
#[expect(
    clippy::io_other_error,
    reason = "the fixture makes an error of text by `io::Error::new`"
)]
fn text_errors() {
    let lent: Box<dyn Error> = "lent".into();
    println!("{:?} {}", measured(&*lent), lent);
    let shared: Box<dyn Error + Send + Sync> = Box::from("shared");
    println!("{:?} {}", measured(&*shared), shared);
    let borrowed = boxed(Cow::Borrowed("borrowed"));
    println!("{:?} {}", measured(&*borrowed), borrowed);
    let owned: Box<dyn Error> = Box::from(Cow::<str>::Owned(String::from("owned")));
    println!("{:?} {}", measured(&*owned), owned);
    if let Err(questioned) = questioned(Cow::Borrowed("questioned")) {
        println!("{:?} {}", measured(&*questioned), questioned);
    }
    let generic = boxed("generic");
    println!("{:?} {:?}", measured(&*generic), generic);
    let io = std::io::Error::new(std::io::ErrorKind::Other, "io");
    println!("{io} {:?}", io.kind());
    let other = std::io::Error::other(Cow::Borrowed("other"));
    println!("{other} {:?}", other.kind());
}

pub fn main() {
    formatting();
    comparisons_and_views();
    writers_and_hashers();
    errors_and_any();
    conversions();
    text_errors();
}
