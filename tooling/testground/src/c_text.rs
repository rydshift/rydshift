//! Covers: fixtures::c_strings.
//! C strings: made of text, of bytes and of vectors, taken apart with and without their nul,
//! read as text, boxed, shared and borrowed as a `Cow`, compared, hashed and written, each error
//! of making one, and each of them handed to generic code through the bounds the standard
//! library implements.

use std::borrow::{Borrow, Cow};
use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::ffi::{CStr, CString, FromBytesUntilNulError, FromBytesWithNulError, NulError};
use std::fmt::{Debug, Display};
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::num::NonZero;
use std::ops::{Deref, Index, RangeFrom, RangeFull};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

fn hashed<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn shown<T: Debug + ?Sized>(value: &T) -> String {
    format!("{value:?}")
}

fn ordered<T: Ord + ?Sized>(left: &T, right: &T) -> std::cmp::Ordering {
    left.cmp(right)
}

fn equal<T: PartialEq<U> + ?Sized, U: ?Sized>(left: &T, right: &U) -> bool {
    left == right
}

fn viewed<T: AsRef<CStr>>(value: T) -> usize {
    value.as_ref().count_bytes()
}

fn borrowed<T: Borrow<CStr>>(value: &T) -> String {
    format!("{:?}", value.borrow())
}

fn dereferenced<T: Deref<Target = CStr>>(value: &T) -> bool {
    value.is_empty()
}

fn indexed<T: Index<RangeFull, Output = CStr>>(value: &T) -> &CStr {
    &value[..]
}

fn tail<T: Index<RangeFrom<usize>, Output = CStr> + ?Sized>(value: &T, from: usize) -> &CStr {
    &value[from..]
}

fn stepped<I: Iterator<Item = u8> + FusedIterator + Clone + Debug>(mut bytes: I) -> String {
    let copy = bytes.clone();
    let first = bytes.next();
    let marker = format!("{bytes:?}");
    let marker = marker
        .split("phantom: ")
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    format!(
        "{first:?} {:?} {:?} {} {:?} {marker}",
        bytes.size_hint(),
        copy.collect::<Vec<u8>>(),
        bytes.clone().count(),
        bytes.by_ref().last()
    ) + &format!(" {:?} {:?}", bytes.next(), bytes.size_hint())
}

fn made<T: Into<Vec<u8>>>(value: T) -> Result<CString, NulError> {
    CString::new(value)
}

fn defaulted<T: Default + Debug>() -> String {
    format!("{:?}", T::default())
}

fn cloned<T: Clone + Debug>(value: &T) -> String {
    format!("{:?}", value.clone())
}

fn owned_copy<T: ToOwned + ?Sized>(value: &T) -> T::Owned {
    value.to_owned()
}

fn converted<T: From<CString> + Debug>(value: CString) -> String {
    format!("{:?}", T::from(value))
}

fn into_bytes<T: Into<Vec<u8>>>(value: T) -> Vec<u8> {
    value.into()
}

fn tried<T: TryFrom<CString, Error = E> + Debug, E: Debug>(value: CString) -> String {
    format!("{:?}", T::try_from(value))
}

fn parsed<T: FromStr<Err = E> + Debug, E: Debug>(text: &str) -> String {
    format!("{:?}", text.parse::<T>())
}

fn reported<E: Error>(error: &E) -> String {
    format!("{error} | {error:?} | {}", error.source().is_some())
}

#[expect(
    clippy::byte_char_slices,
    reason = "the fixture makes `NonZero` bytes of an array of byte literals"
)]
fn made_of_text() {
    let owned = CString::new("hello").unwrap_or_default();
    println!(
        "{owned:?} {:?} {:?}",
        owned.as_bytes(),
        owned.as_bytes_with_nul()
    );
    let from_vector = CString::new(vec![b'a', b'b']).unwrap_or_default();
    println!("{from_vector:?} {}", from_vector.as_c_str().count_bytes());
    let from_array = CString::new(*b"xyz").unwrap_or_default();
    println!("{from_array:?}");
    let from_string = CString::new(String::from("owned")).unwrap_or_default();
    println!("{from_string:?}");
    let mut buffer = *b"mut";
    let from_mutable = CString::new(&mut buffer[..]).unwrap_or_default();
    println!("{from_mutable:?}");
    match CString::new("a\0b") {
        Ok(text) => println!("made {text:?}"),
        Err(error) => {
            println!("{} {error}", error.nul_position());
            println!("{error:?} {:?}", error.clone().into_vec());
            let vector = error.into_vec();
            println!("{} {}", vector.len(), vector.capacity());
        }
    }
    match CString::new(vec![0u8, 1]) {
        Ok(text) => println!("made {text:?}"),
        Err(error) => println!("{} {:?}", error.nul_position(), error.into_vec()),
    }
    let parsed: Result<CString, NulError> = "parsed".parse();
    println!("{parsed:?}");
    let non_zero: Vec<NonZero<u8>> = [b'n', b'z'].into_iter().filter_map(NonZero::new).collect();
    println!("{:?}", CString::from(non_zero));
}

#[expect(
    clippy::const_is_empty,
    reason = "the fixture asks an empty literal whether it is empty"
)]
fn taken_apart() {
    let owned = c"bytes".to_owned();
    let vector = owned.clone().into_bytes();
    println!("{vector:?} {} {}", vector.len(), vector.capacity());
    let with_nul = owned.clone().into_bytes_with_nul();
    println!("{with_nul:?} {}", with_nul.capacity());
    let literal: &CStr = c"lit\x01";
    println!(
        "{literal:?} {:?} {:?} {} {}",
        literal.to_bytes(),
        literal.to_bytes_with_nul(),
        literal.count_bytes(),
        literal.is_empty()
    );
    println!("{:?} {}", c"", c"".is_empty());
    let boxed = owned.clone().into_boxed_c_str();
    println!("{boxed:?}");
    println!("{:?}", boxed.into_c_string());
    println!("{:?}", Vec::from(owned));
}

#[expect(
    clippy::manual_c_str_literals,
    reason = "the fixture makes a C string of a byte string at run time"
)]
fn read_as_text() {
    let valid = c"text";
    println!("{:?} {:?}", valid.to_str(), valid.to_string_lossy());
    let invalid = CStr::from_bytes_with_nul(b"hi\xff\0").unwrap_or_default();
    println!(
        "{invalid:?} {:?} {:?}",
        invalid.to_str(),
        invalid.to_string_lossy()
    );
    println!(
        "[{}] [{:>6}] [{:<6}] [{:.2}]",
        invalid.display(),
        c"ab".display(),
        c"cd".display(),
        c"efgh".display()
    );
    println!("{:?}", c"quote\"tab\tback\\é\u{301}".display());
    match invalid.to_owned().into_string() {
        Ok(text) => println!("text {text}"),
        Err(error) => {
            println!("{error} | {error:?}");
            println!(
                "{:?} {:?}",
                error.utf8_error(),
                error.source().map(|source| source.to_string())
            );
            if let Some(source) = error.source() {
                println!(
                    "{} {:?}",
                    std::mem::size_of_val(source),
                    source.downcast_ref::<std::str::Utf8Error>()
                );
            }
            println!("{:?}", error.into_cstring());
        }
    }
    let text = c"fine".to_owned().into_string().unwrap_or_default();
    println!("{text} {} {}", text.len(), text.capacity());
    println!("{:?}", String::try_from(c"try".to_owned()));
    println!("{:?}", String::try_from(invalid.to_owned()));
}

#[expect(
    clippy::manual_c_str_literals,
    reason = "the fixture makes C strings of byte strings, some refused, at run time"
)]
fn made_of_bytes() {
    println!("{:?}", CStr::from_bytes_with_nul(b"ok\0"));
    println!("{:?}", CStr::from_bytes_with_nul(b"o\0k\0"));
    println!("{:?}", CStr::from_bytes_with_nul(b"ok"));
    println!("{:?}", CStr::from_bytes_until_nul(b"up\0to"));
    println!("{:?}", CStr::from_bytes_until_nul(b"none"));
    if let Err(error) = CStr::from_bytes_with_nul(b"a\0b\0") {
        let position = match error {
            FromBytesWithNulError::InteriorNul { position } => position,
            FromBytesWithNulError::NotNulTerminated => 99,
        };
        println!("{position} {error} {}", cloned(&error));
    }
    if let Err(error) = CStr::from_bytes_until_nul(b"none") {
        let copied: FromBytesUntilNulError = error;
        println!("{copied} {copied:?} {}", copied == error);
    }
    match CString::from_vec_with_nul(b"vec\0".to_vec()) {
        Ok(text) => println!("{text:?}"),
        Err(error) => println!("{error}"),
    }
    for bytes in [b"in\0side\0".to_vec(), b"open".to_vec()] {
        if let Err(error) = CString::from_vec_with_nul(bytes) {
            println!("{error} | {error:?} | {:?}", error.as_bytes());
            println!("{:?}", error.into_bytes());
        }
    }
}

fn held() {
    let owned = CString::from(c"held");
    let boxed: Box<CStr> = Box::from(c"boxed");
    let from_owned: Box<CStr> = owned.clone().into();
    println!("{boxed:?} {from_owned:?} {:?}", boxed.clone());
    let shared: Rc<CStr> = Rc::from(c"shared");
    let atomic: Arc<CStr> = Arc::from(owned.clone());
    println!("{shared:?} {atomic:?} {}", shared.count_bytes());
    let borrowed: Cow<'_, CStr> = Cow::from(c"cow");
    let owning: Cow<'_, CStr> = Cow::from(owned.clone());
    let lent: Cow<'_, CStr> = Cow::from(&owned);
    println!("{borrowed:?} {owning:?} {lent:?}");
    println!(
        "{:?} {:?}",
        CString::from(borrowed.clone()),
        Box::<CStr>::from(owning.clone())
    );
    println!("{:?}", CString::from(Box::<CStr>::from(c"back")));
    println!(
        "{:?} {:?} {:?}",
        <Box<CStr>>::default(),
        <Rc<CStr>>::default(),
        CString::default()
    );
    println!("{:?}", <&CStr>::default());
}

fn compared() {
    let owned = CString::from(c"same");
    let other = c"samf";
    println!(
        "{} {} {}",
        owned == *c"same",
        *c"same" == owned,
        owned.as_c_str() == c"same"
    );
    println!("{} {}", owned == c"same", owned == Cow::Borrowed(c"same"));
    println!(
        "{} {}",
        Cow::Borrowed(c"same") == owned,
        Cow::<CStr>::Owned(owned.clone()) == *c"same"
    );
    println!(
        "{:?} {:?}",
        owned.as_c_str().cmp(other),
        c"ab".partial_cmp(c"a")
    );
    println!("{:?} {:?}", owned.cmp(&other.to_owned()), c"".cmp(c"\x01"));
    println!(
        "{} {}",
        hashed(c"same") == hashed(owned.as_c_str()),
        hashed(&owned) == hashed(&owned.clone())
    );
}

fn through_bounds() {
    let owned = CString::from(c"bound");
    println!(
        "{} {} {}",
        shown(c"x\xffy"),
        shown(&owned),
        shown(&c"d".display())
    );
    println!(
        "{:?} {:?}",
        ordered(c"a", c"b"),
        ordered(&owned, &CString::from(c"bound"))
    );
    println!(
        "{} {} {}",
        equal(&owned, c"bound"),
        equal(c"bound", &owned),
        equal(&owned, &Cow::Borrowed(c"other"))
    );
    println!(
        "{} {} {}",
        viewed(&owned),
        viewed(owned.clone()),
        viewed(c"four")
    );
    println!(
        "{} {}",
        borrowed(&owned),
        borrowed(&Box::<CStr>::from(c"boxed"))
    );
    println!("{} {:?}", dereferenced(&owned), indexed(&owned));
    println!(
        "{:?} {:?} {:?}",
        made("text"),
        made(vec![1u8, 0]),
        made(b"array")
    );
    println!("{:?}", made(owned.clone()));
    println!(
        "{} {} {}",
        defaulted::<CString>(),
        defaulted::<&CStr>(),
        defaulted::<Box<CStr>>()
    );
    println!("{} {}", cloned(&owned), cloned(&Box::<CStr>::from(c"cl")));
    let made_owned: CString = owned_copy(c"owned");
    println!("{made_owned:?}");
    println!(
        "{} {}",
        converted::<Vec<u8>>(owned.clone()),
        converted::<Box<CStr>>(owned.clone())
    );
    println!(
        "{} {}",
        converted::<Rc<CStr>>(owned.clone()),
        converted::<Cow<'_, CStr>>(owned.clone())
    );
    println!("{:?}", into_bytes(owned.clone()));
    println!("{}", tried::<String, _>(owned.clone()));
    println!(
        "{}",
        tried::<String, _>(CString::from_vec_with_nul(vec![0xc3, 0]).unwrap_or_default())
    );
    println!(
        "{} {}",
        parsed::<CString, _>("parse"),
        parsed::<CString, _>("nu\0l")
    );
    if let Err(error) = CString::new("x\0") {
        println!("{}", reported(&error));
    }
    if let Err(error) = c"\xff".to_owned().into_string() {
        println!("{}", reported(&error));
    }
    if let Err(error) = CStr::from_bytes_with_nul(b"") {
        println!("{}", reported(&error));
    }
    if let Err(error) = CStr::from_bytes_until_nul(b"") {
        println!("{}", reported(&error));
    }
    if let Err(error) = CString::from_vec_with_nul(Vec::new()) {
        println!("{}", reported(&error));
    }
    if let Err(error) = CString::new("dyn\0") {
        let boxed: Box<dyn Error> = Box::new(error);
        println!("{boxed} {boxed:?}");
    }
    let displayed: &dyn Display = &c"shown".display();
    println!("{displayed}");
}

fn indexed_and_stepped() {
    let text = c"hello";
    println!("{:?} {:?} {:?}", &text[1..], &text[4..], &text[5..]);
    let owned = CString::from(text);
    println!("{:?} {:?}", tail(text, 2), tail(owned.as_c_str(), 5));
    println!("{:?}", &owned.as_c_str()[3..]);
    let mut bytes = c"ab\xff".bytes();
    println!("{:?} {}", bytes.size_hint(), bytes.clone().count());
    println!("{:?} {:?}", bytes.next(), bytes.size_hint());
    let rest: Vec<u8> = bytes.clone().collect();
    println!(
        "{rest:?} {:?} {:?} {:?}",
        bytes.next(),
        bytes.next(),
        bytes.next()
    );
    println!(
        "{:?} {:?} {}",
        bytes.next(),
        bytes.size_hint(),
        bytes.count()
    );
    println!("{:?}", c"".bytes().size_hint());
    let debug = format!("{:?}", c"x".bytes());
    println!(
        "{} {}",
        debug.starts_with("Bytes { ptr: 0x"),
        debug.split("phantom: ").nth(1).unwrap_or_default()
    );
    let mapped: String = c"map".bytes().map(char::from).collect();
    println!("{mapped} {}", stepped(c"steps".bytes()));
    println!("{}", stepped(owned.bytes()));
}

pub fn main() {
    made_of_text();
    taken_apart();
    read_as_text();
    made_of_bytes();
    held();
    compared();
    through_bounds();
    indexed_and_stepped();
}

/// A `CStr` indexed from past the end of its nul.
pub fn panic_case_index_past_nul() {
    let text = c"ab";
    let start = text.count_bytes() + 1;
    println!("{:?}", &text[start..]);
}

/// A `CStr` indexed from past the end of its nul through an `Index` bound, which panics where the
/// generic function indexes it.
pub fn panic_case_index_past_nul_through_bound() {
    let text = c"ab";
    let start = text.count_bytes() + 1;
    println!("{:?}", tail(text, start));
}

/// A nul in the text given to `CString::new`, unwrapped.
pub fn panic_case_interior_nul() {
    let made = CString::new("in\0side");
    println!("{:?}", made.unwrap());
}

/// Bytes with no nul at their end, as `CStr::from_bytes_with_nul` refuses them, expected.
pub fn panic_case_not_nul_terminated() {
    let made = CStr::from_bytes_with_nul(b"open");
    println!("{:?}", made.expect("a C string"));
}
