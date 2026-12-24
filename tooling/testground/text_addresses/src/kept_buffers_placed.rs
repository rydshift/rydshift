//! Covers: fixtures_text_addresses::kept_buffers.
//! Owned conversions that hand a buffer on, each where the buffer lies, as Rust's reuse the
//! allocation: a string's bytes and the string made of them again, the vector `from_utf8` gives
//! back in its error, a path and operating-system text made of a string, boxed, unboxed and made
//! a string again, operating-system text that is no UTF-8 given back, and the bytes and the
//! string of a C string, and the C string its error gives back, and a string boxed as text and
//! unboxed, boxed text made of a string and of borrowed text, its clone and its default; and the
//! strings and vectors Rust allocates from borrowed text and bytes, each of which lies elsewhere,
//! and a string made a string, which is itself. Each line says whether what was made lies where
//! its source did. Every buffer holds exactly its bytes, so boxing one moves nothing.

use std::borrow::Cow;
use std::ffi::{CString, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

/// Where `text` starts, by its address, or 0 where there is none.
fn at(text: Option<&str>) -> usize {
    text.map_or(0, |text| text.as_ptr().addr())
}

pub fn main() {
    strings();
    paths();
    unchanged();
    c_strings();
    boxed_strs();
    owned_copies();
    owned_texts_reached();
}

/// A string's buffer as bytes and as a string again.
fn strings() {
    let text = String::from("kept text");
    let start = text.as_ptr().addr();
    let bytes = text.into_bytes();
    let into_bytes = bytes.as_ptr().addr() == start;
    let made = String::from_utf8(bytes);
    let from_utf8 = match &made {
        Ok(made) => made.as_ptr().addr() == start,
        Err(_) => false,
    };
    println!("into_bytes {into_bytes} from_utf8 {from_utf8}");
    let Ok(made) = made else {
        return;
    };
    let vector = Vec::from(made);
    let vec_from = vector.as_ptr().addr() == start;
    // SAFETY: the bytes are the UTF-8 of "kept text".
    let made = unsafe { String::from_utf8_unchecked(vector) };
    let unchecked = made.as_ptr().addr() == start;
    println!("vec_from {vec_from} unchecked {unchecked}");
    let invalid: Vec<u8> = vec![b'k', 0xFF];
    let lies = invalid.as_ptr().addr();
    let given_back = match String::from_utf8(invalid) {
        Ok(_) => None,
        Err(error) => Some(error.into_bytes().as_ptr().addr() == lies),
    };
    println!("given_back {given_back:?}");
}

/// A string's buffer as a path and as operating-system text, boxed and unboxed, and a string again.
fn paths() {
    let text = String::from("dir/kept");
    let start = text.as_ptr().addr();
    let path = PathBuf::from(text);
    let path_from = at(path.to_str()) == start;
    let boxed = path.into_boxed_path();
    let boxed_path = at(boxed.to_str()) == start;
    let unboxed = boxed.into_path_buf();
    let unboxed_path = at(unboxed.to_str()) == start;
    let os = unboxed.into_os_string();
    let into_os_string = at(os.to_str()) == start;
    println!("path_from {path_from} boxed {boxed_path} unboxed {unboxed_path} os {into_os_string}");
    let boxed_os = os.into_boxed_os_str();
    let boxed_os_str = at(boxed_os.to_str()) == start;
    let os = boxed_os.into_os_string();
    let unboxed_os = at(os.to_str()) == start;
    let into_string = match os.into_string() {
        Ok(made) => made.as_ptr().addr() == start,
        Err(_) => false,
    };
    println!("boxed_os {boxed_os_str} unboxed_os {unboxed_os} into_string {into_string}");
    let other = String::from("os text");
    let lies = other.as_ptr().addr();
    let os_from = at(OsString::from(other).to_str()) == lies;
    let path_string = String::from("path text");
    let path_lies = path_string.as_ptr().addr();
    let path_buf = PathBuf::from(path_string);
    let path_into_string = match path_buf.into_os_string().into_string() {
        Ok(made) => made.as_ptr().addr() == path_lies,
        Err(_) => false,
    };
    println!("os_from {os_from} path_into_string {path_into_string}");
}

/// Operating-system text that is no UTF-8, given back where it lies.
fn unchanged() {
    let bytes: Vec<u8> = vec![b'o', 0xFF];
    let lies = bytes.as_ptr().addr();
    let os = OsString::from_vec(bytes);
    let given_back = match os.into_string() {
        Ok(_) => None,
        Err(same) => Some(same.into_vec().as_ptr().addr() == lies),
    };
    println!("os given_back {given_back:?}");
}

/// A C string's buffer as its bytes, with and without the nul, and as a string.
#[expect(
    dangling_pointers_from_temporaries,
    reason = "the fixture reads only the address of each result, taken while the result lives"
)]
fn c_strings() {
    let bytes = b"kept c\0".to_vec();
    let lies = bytes.as_ptr().addr();
    let Ok(owned) = CString::from_vec_with_nul(bytes) else {
        return;
    };
    let from_vec_with_nul = at(owned.to_str().ok()) == lies;
    let into_bytes = owned.into_bytes().as_ptr().addr() == lies;
    println!("from_vec_with_nul {from_vec_with_nul} c_into_bytes {into_bytes}");
    let Ok(with_nul) = CString::from_vec_with_nul(b"with nul\0".to_vec()) else {
        return;
    };
    let start = at(with_nul.to_str().ok());
    let with_nul = with_nul.into_bytes_with_nul().as_ptr().addr() == start;
    let Ok(text) = CString::from_vec_with_nul(b"c text\0".to_vec()) else {
        return;
    };
    let text_start = at(text.to_str().ok());
    let into_string = match text.into_string() {
        Ok(made) => made.as_ptr().addr() == text_start,
        Err(_) => false,
    };
    println!("with_nul {with_nul} c_into_string {into_string}");
    let invalid: Vec<u8> = vec![b'c', 0xFF, 0];
    let invalid_lies = invalid.as_ptr().addr();
    let Ok(invalid) = CString::from_vec_with_nul(invalid) else {
        return;
    };
    let given_back = match invalid.into_string() {
        Ok(_) => None,
        Err(error) => {
            let inner = error.into_cstring().into_bytes_with_nul();
            Some(inner.as_ptr().addr() == invalid_lies)
        }
    };
    println!("c given_back {given_back:?}");
}

/// A string's buffer as boxed text, moved and made a string again; boxed text made of a string
/// and back, and of borrowed text, which it copies; a clone, which has a buffer of its own; and
/// empty boxed text, which has none and lies at its alignment.
fn boxed_strs() {
    let text = String::from("boxed text");
    let start = text.as_ptr().addr();
    let boxed = text.into_boxed_str();
    let into_boxed = boxed.as_ptr().addr() == start;
    let moved = boxed;
    let still = moved.as_ptr().addr() == start;
    println!("into_boxed_str {into_boxed} moved {still}");
    let copy = moved.clone();
    let cloned = copy.as_ptr().addr() == start;
    let made = moved.into_string();
    let into_string = made.as_ptr().addr() == start;
    println!("cloned {cloned} into_string {into_string}");
    println!("boxed {copy} {made} {}", copy.len());
    let from_string = String::from("from string");
    let string_lies = from_string.as_ptr().addr();
    let boxed_from = Box::<str>::from(from_string);
    let box_from_string = boxed_from.as_ptr().addr() == string_lies;
    let borrowed = "borrowed";
    let boxed_borrowed = Box::<str>::from(borrowed);
    let box_from_str = boxed_borrowed.as_ptr().addr() == borrowed.as_ptr().addr();
    println!("box_from_string {box_from_string} box_from_str {box_from_str}");
    let back = String::from(boxed_from);
    let string_from_box = back.as_ptr().addr() == string_lies;
    let empty = Box::<str>::default();
    let dangles = empty.as_ptr().addr() == 1;
    println!("string_from_box {string_from_box} empty_dangles {dangles}");
}

/// Strings and vectors Rust allocates from borrowed text and bytes, and clones, each in a buffer of
/// its own: every line says it lies elsewhere than what it was made from.
#[expect(
    clippy::useless_format,
    reason = "the fixture holds the string `format!` of one argument allocates"
)]
#[expect(
    clippy::repeat_once,
    reason = "the fixture holds `repeat(1)`, which makes a buffer of its own"
)]
fn owned_copies() {
    let text = "borrowed text";
    let lies = text.as_ptr().addr();
    let from = String::from(text);
    let owned = text.to_owned();
    let string = text.to_string();
    let from_own = from.as_ptr().addr() != lies;
    let owned_own = owned.as_ptr().addr() != lies;
    let string_own = string.as_ptr().addr() != lies;
    println!("from {from_own} to_owned {owned_own} to_string {string_own}");
    let into: String = text.into();
    let formatted = format!("{text}");
    let repeated = text.repeat(1);
    let into_own = into.as_ptr().addr() != lies;
    let format_own = formatted.as_ptr().addr() != lies;
    let repeat_own = repeated.as_ptr().addr() != lies;
    println!("into {into_own} format {format_own} repeat {repeat_own}");
    let cloned = from.clone();
    let clone_own = cloned.as_ptr().addr() != from.as_ptr().addr();
    let cow: Cow<'_, str> = Cow::Borrowed(text);
    let into_owned = cow.into_owned();
    let into_owned_own = into_owned.as_ptr().addr() != lies;
    println!("clone {clone_own} into_owned {into_owned_own}");
    let bytes: &[u8] = b"borrowed bytes";
    let vector = bytes.to_vec();
    let vector_clone = vector.clone();
    let to_vec_own = vector.as_ptr().addr() != bytes.as_ptr().addr();
    let clone_vec_own = vector_clone.as_ptr().addr() != vector.as_ptr().addr();
    println!("to_vec {to_vec_own} vec_clone {clone_vec_own}");
}

/// What generic code, a `Cow`, parsing and a template with no arguments make of borrowed text,
/// each in a buffer of its own, and the `to_string` of an owned `Cow`, a copy; then a string with
/// room to spare made a string, directly and through an owned `Cow`, which is that string, its
/// buffer and room kept.
#[expect(
    clippy::useless_format,
    reason = "the fixture holds the string `format!` of a template with no arguments allocates"
)]
#[expect(
    clippy::useless_conversion,
    reason = "the fixture holds a string made a string keeps its buffer"
)]
#[expect(
    dangling_pointers_from_temporaries,
    reason = "the fixture reads only the address of each result, taken while the result lives"
)]
fn owned_texts_reached() {
    let text = "reached text";
    let lies = text.as_ptr().addr();
    let shown_own = shown(text).as_ptr().addr() != lies;
    let stringed_own = stringed(text).as_ptr().addr() != lies;
    let parsed_own = text.parse::<String>().unwrap_or_default().as_ptr().addr() != lies;
    println!("shown {shown_own} stringed {stringed_own} parsed {parsed_own}");
    let borrowed: Cow<'_, str> = Cow::Borrowed(text);
    let cow_shown_own = borrowed.to_string().as_ptr().addr() != lies;
    let cow_from_own = String::from(borrowed.clone()).as_ptr().addr() != lies;
    let cow_stringed_own = stringed(borrowed.clone()).as_ptr().addr() != lies;
    let cow_boxed_own = Box::<str>::from(borrowed.clone()).as_ptr().addr() != lies;
    println!(
        "cow to_string {cow_shown_own} from {cow_from_own} stringed {cow_stringed_own} boxed {cow_boxed_own}"
    );
    let collected: String = std::iter::once(borrowed).collect();
    let collected_own = collected.as_ptr().addr() != lies;
    let literal_own = format!("reached text").as_ptr().addr() != lies;
    let cloned_own = cloned(&collected).as_ptr().addr() != collected.as_ptr().addr();
    println!("collected {collected_own} literal {literal_own} cloned {cloned_own}");
    let some: Option<String> = std::iter::once(Some(Cow::Borrowed(text))).collect();
    let ok: Result<String, u8> = std::iter::once(Ok(Cow::Borrowed(text))).collect();
    let some_own = at(some.as_deref()) != lies;
    let ok_own = at(ok.as_deref().ok()) != lies;
    println!("collected some {some_own} ok {ok_own}");
    let owned: Cow<'_, str> = Cow::Owned(String::from(text));
    let owned_shown_own = owned.to_string().as_ptr().addr() != owned.as_ptr().addr();
    println!("owned cow to_string {owned_shown_own}");
    let mut room = String::with_capacity(32);
    room.push_str(text);
    let room_at = room.as_ptr().addr();
    let same = String::from(room);
    let kept = same.as_ptr().addr() == room_at;
    println!("string from string kept {kept} room {}", same.capacity());
    let mut spare = String::with_capacity(32);
    spare.push_str(text);
    let spare_at = spare.as_ptr().addr();
    let given = String::from(Cow::<str>::Owned(spare));
    let given_kept = given.as_ptr().addr() == spare_at;
    println!(
        "string from owned cow kept {given_kept} room {}",
        given.capacity()
    );
}

/// `to_string` by the bound generic code is handed.
fn shown<T: ToString + ?Sized>(value: &T) -> String {
    value.to_string()
}

/// A string by the `From` generic code is handed.
fn stringed<S>(value: S) -> String
where
    String: From<S>,
{
    String::from(value)
}

/// A clone by the `Clone` generic code is handed.
fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}
