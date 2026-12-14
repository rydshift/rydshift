//! A string's byte buffer capacity: empty and preallocated strings, amortized and exact
//! reservations, pushes of each UTF-8 width, insertion, shrinking, cloning and byte buffers;
//! `format!` sized by its estimate; `to_string` as the standard library specializes it at each
//! type, in generic code too; what removes text, which keeps the buffer; what makes text
//! anew: `replace` by each pattern, `replacen`, case mappings and joins; and borrowed text as
//! the value and the key of a map whose keys are strings.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Display;
use std::num::NonZeroU32;
use std::ops::Bound;

fn shown<T: Display>(value: T) -> usize {
    value.to_string().capacity()
}

#[expect(
    clippy::useless_format,
    reason = "a `format!` of a literal alone is sized as the literal, apart from one with arguments"
)]
fn formatted() {
    let number = 5;
    println!(
        "format {} {} {} {} {} {}",
        format!("abc").capacity(),
        format!("{number}").capacity(),
        format!("x{number}y").capacity(),
        format!("{number}0123456789abcdefgh").capacity(),
        format!("{number:>20}").capacity(),
        format!("{number} and {number:?} and {:.3}", 1.5).capacity()
    );
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a reference's `to_string` is not its referent's, which the standard library specializes"
)]
fn converted() {
    println!(
        "to_string {} {} {} {} {} {} {} {} {} {} {} {}",
        5i32.to_string().capacity(),
        (-5i32).to_string().capacity(),
        5u32.to_string().capacity(),
        255u8.to_string().capacity(),
        (-1i8).to_string().capacity(),
        i128::MIN.to_string().capacity(),
        'é'.to_string().capacity(),
        true.to_string().capacity(),
        "abc".to_string().capacity(),
        String::with_capacity(30).to_string().capacity(),
        Cow::Borrowed("ab").to_string().capacity(),
        1.5f64.to_string().capacity()
    );
    let five = NonZeroU32::new(5).unwrap_or(NonZeroU32::MIN);
    println!(
        "shown {} {} {} {} {} {}",
        shown(5i32),
        shown(&5i32),
        shown("ab"),
        shown(String::from("abc")),
        shown(&String::from("abc")),
        shown(five)
    );
}

#[expect(
    clippy::manual_pattern_char_comparison,
    reason = "a closure pattern starts `replace` from nothing, where a `char` starts it at the text's length"
)]
fn remade() {
    let text = "a-b-c-d-e-f-g-h-i-j";
    println!(
        "replace {} {} {} {} {} {} {}",
        text.replace('-', "+").capacity(),
        text.replace("-", "+").capacity(),
        text.replace('-', "==").capacity(),
        text.replace("-b", "").capacity(),
        text.replace(|character: char| character == '-', "+")
            .capacity(),
        text.replace(['a', 'b'], "xyz").capacity(),
        text.replacen('-', "+", 2).capacity()
    );
    println!(
        "case {} {} {} {} {}",
        "hello".to_uppercase().capacity(),
        "straße".to_uppercase().capacity(),
        "ΣΑΣ ΟΔΟΣ".to_lowercase().capacity(),
        "abcdefghijklmnopqrstuvwxyzß".to_uppercase().capacity(),
        "İ".to_lowercase().capacity()
    );
    println!(
        "lossy {} {} {} {}",
        String::from_utf8_lossy(b"clean").into_owned().capacity(),
        String::from_utf8_lossy(b"a\xffb\xe2\x82")
            .into_owned()
            .capacity(),
        "MiXeD".to_ascii_lowercase().capacity(),
        "MiXeD".to_ascii_uppercase().capacity()
    );
    println!(
        "join {} {} {}",
        ["ab", "c", "def"].join("--").capacity(),
        ["ab", "c"].concat().capacity(),
        [String::from("x"), String::from("yz")].join(" ").capacity()
    );
}

fn removed() {
    let mut text = String::with_capacity(32);
    text.push_str("hello, world");
    text.truncate(10);
    let popped = text.pop();
    let removed = text.remove(0);
    text.retain(|character| character != 'l');
    let drained: String = text.drain(..2).collect();
    println!(
        "repeat {} {} {}",
        "ab".repeat(3).capacity(),
        "".repeat(usize::MAX).capacity(),
        "é".repeat(0).capacity()
    );
    println!(
        "removed {} {:?} {:?} {} {}",
        text.capacity(),
        popped,
        removed,
        drained,
        drained.capacity()
    );
}

fn print_growth(text: &str) {
    let mut string = String::new();
    print!("{}:", text.len());
    for character in text.chars() {
        string.push(character);
        print!(" {}", string.capacity());
    }
    println!();
}

/// Text kept in maps whose keys are strings: a borrowed text as the value, and as the key.
fn owned() {
    let project: &str = "app";
    let mut sorted: BTreeMap<String, &str> = BTreeMap::new();
    let mut hashed: HashMap<String, &str> = HashMap::new();
    sorted.insert(String::from("first"), project);
    let replaced = sorted.insert(String::from("first"), "lib");
    hashed.insert(String::from("first"), project);
    *sorted.entry(String::from("second")).or_insert(project) = "bin";
    println!(
        "{replaced:?} {sorted:?} {:?} {:?} {}",
        hashed.get("first").map(|owner| owner.len()),
        sorted
            .range::<str, _>((Bound::Excluded("first"), Bound::Unbounded))
            .next(),
        sorted["second"].len()
    );
}

#[expect(
    clippy::single_char_add_str,
    reason = "`insert_str` reserves for the text it inserts, as `insert` of a char reserves for its own"
)]
pub fn main() {
    let empty = String::new();
    println!("new {}", empty.capacity());
    for capacity in [0, 1, 7, 8, 9, 15, 16, 17, 100, 129] {
        println!(
            "with {capacity} {}",
            String::with_capacity(capacity).capacity()
        );
    }
    print_growth("abcdefghijklmnopq");
    print_growth("aé€🦀abcdefghi");

    let mut reserved = String::with_capacity(3);
    println!("reserve {}", reserved.capacity());
    reserved.reserve(1);
    println!("reserve {}", reserved.capacity());
    reserved.push_str("ab");
    println!("push-str {}", reserved.capacity());
    reserved.reserve(20);
    println!("reserve {}", reserved.capacity());
    reserved.reserve_exact(40);
    println!("exact {}", reserved.capacity());
    reserved.shrink_to(20);
    println!("shrink {}", reserved.capacity());
    reserved.shrink_to_fit();
    println!("fit {}", reserved.capacity());
    reserved.insert(1, '🦀');
    println!("insert {}", reserved.capacity());
    reserved.insert_str(0, "€");
    println!("insert-str {}", reserved.capacity());
    reserved.clear();
    println!("clear {}", reserved.capacity());

    let mut roomy = String::with_capacity(100);
    roomy.push_str("hello");
    println!("clone {}", roomy.clone().capacity());
    println!("bytes {}", roomy.into_bytes().capacity());

    let mut bytes = Vec::with_capacity(40);
    bytes.extend_from_slice(b"hello");
    let from = String::from_utf8(bytes).unwrap();
    println!("utf8 {}", from.capacity());

    let chars: String = (0..7).map(|_| 'a').collect();
    let filtered_chars: String = (0..7).filter(|_| true).map(|_| 'a').collect();
    let strs: String = ["a", "bc", "def"].into_iter().collect();
    let many_strs: String = ["a"; 10].into_iter().collect();
    let filtered_strs: String = ["a", "bc", "def"].into_iter().filter(|_| true).collect();
    let strings: String = [String::with_capacity(20), String::from("abc")]
        .into_iter()
        .collect();
    let mut small_strings = vec![String::new()];
    small_strings.extend((0..10).map(|_| String::from("a")));
    let strings_small: String = small_strings.into_iter().collect();
    println!(
        "collect {} {} {} {} {} {} {}",
        chars.capacity(),
        filtered_chars.capacity(),
        strs.capacity(),
        many_strs.capacity(),
        filtered_strs.capacity(),
        strings.capacity(),
        strings_small.capacity()
    );
    formatted();
    converted();
    remade();
    removed();
    owned();
}

pub fn panic_case_capacity_overflow() {
    let mut string = String::new();
    string.reserve(usize::MAX);
}
