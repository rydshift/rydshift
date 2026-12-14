//! Covers: fixtures_capacity::string_capacity, fixtures_capacity::string_extend_capacity.
//! A string's byte capacity: empty and preallocated, grown by pushes of each UTF-8 width,
//! reserved, exactly or not, shrunk, inserted into, cleared, cloned and given up as bytes;
//! collected and extended from chars, `&str`s and `String`s, each `Extend` growing it its own
//! way, in generic code too; `format!` sized by its estimate; `to_string` as the standard library
//! specializes it at each type; what removes text, which keeps the buffer; what makes text
//! anew: `replace` by each pattern, `replacen`, `repeat`, case mappings, lossy decoding, joins;
//! and borrowed text as the value and the key of a map whose keys are strings.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Display;
use std::num::NonZeroU32;
use std::ops::Bound;

fn shown<T: Display>(value: T) -> usize {
    value.to_string().capacity()
}

fn extended_by<I: IntoIterator>(mut text: String, items: I) -> String
where
    String: Extend<I::Item>,
{
    text.extend(items);
    text
}

fn growth(text: &str) -> Vec<usize> {
    let mut string = String::new();
    text.chars()
        .map(|character| {
            string.push(character);
            string.capacity()
        })
        .collect()
}

#[expect(
    clippy::single_char_add_str,
    reason = "`insert_str` reserves for the text it inserts, as `insert` of a char does for its own"
)]
fn room() {
    println!(
        "{} {:?}",
        String::new().capacity(),
        [0, 1, 7, 8, 9, 15, 16, 17, 100, 129]
            .map(|capacity| String::with_capacity(capacity).capacity())
    );
    println!(
        "{:?} {:?}",
        growth("abcdefghijklmnopq"),
        growth("aé€🦀abcdefghi")
    );
    let mut reserved = String::with_capacity(3);
    let mut caps = vec![reserved.capacity()];
    reserved.reserve(1);
    caps.push(reserved.capacity());
    reserved.push_str("ab");
    reserved.reserve(20);
    caps.push(reserved.capacity());
    reserved.reserve_exact(40);
    caps.push(reserved.capacity());
    reserved.shrink_to(20);
    caps.push(reserved.capacity());
    reserved.shrink_to_fit();
    caps.push(reserved.capacity());
    reserved.insert(1, '🦀');
    caps.push(reserved.capacity());
    reserved.insert_str(0, "€");
    caps.push(reserved.capacity());
    reserved.clear();
    caps.push(reserved.capacity());
    let mut roomy = String::with_capacity(100);
    roomy.push_str("hello");
    let mut bytes = Vec::with_capacity(40);
    bytes.extend_from_slice(b"hello");
    let from = String::from_utf8(bytes).unwrap_or_default();
    println!(
        "{caps:?} {} {} {}",
        roomy.clone().capacity(),
        from.capacity(),
        roomy.into_bytes().capacity()
    );
}

fn gathered() {
    let chars: String = (0..7).map(|_| 'a').collect();
    let filtered_chars: String = (0..7).filter(|_| true).map(|_| 'a').collect();
    let strs: String = ["a", "bc", "def"].into_iter().collect();
    let many_strs: String = ["a"; 10].into_iter().collect();
    let strings: String = [String::with_capacity(20), String::from("abc")]
        .into_iter()
        .collect();
    let mut small_strings = vec![String::new()];
    small_strings.extend((0..10).map(|_| String::from("a")));
    let strings_small: String = small_strings.into_iter().collect();
    println!(
        "{:?}",
        [
            chars.capacity(),
            filtered_chars.capacity(),
            strs.capacity(),
            many_strs.capacity(),
            strings.capacity(),
            strings_small.capacity()
        ]
    );
    let mut text = String::new();
    text.extend(['a'; 20]);
    let mut filtered = String::new();
    filtered.extend("abcdefghijklmnopqrstu".chars().filter(|_| true));
    let mut pieces = String::with_capacity(3);
    pieces.extend(["abcd", "efghijklm", "n"]);
    let mut owned = String::from("x");
    owned.extend([String::from("0123456789"), String::from("abc")]);
    let generic = extended_by(String::with_capacity(5), "abcdefgh".chars());
    println!(
        "{:?}",
        [text, filtered, pieces, owned, generic].map(|text| (text.len(), text.capacity()))
    );
}

#[expect(
    clippy::useless_format,
    reason = "a `format!` of a literal alone is sized as the literal, apart from one with arguments"
)]
#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a reference's `to_string` is not its referent's, which the standard library specializes"
)]
fn converted() {
    let number = 5;
    println!(
        "{:?}",
        [
            format!("abc"),
            format!("{number}"),
            format!("x{number}y"),
            format!("{number}0123456789abcdefgh"),
            format!("{number:>20}"),
            format!("{number} and {number:?} and {:.3}", 1.5)
        ]
        .map(|text| text.capacity())
    );
    println!(
        "{:?}",
        [
            5_i32.to_string(),
            (-5_i32).to_string(),
            255_u8.to_string(),
            (-1_i8).to_string(),
            i128::MIN.to_string(),
            'é'.to_string(),
            true.to_string(),
            "abc".to_string(),
            String::with_capacity(30).to_string(),
            Cow::Borrowed("ab").to_string(),
            1.5_f64.to_string()
        ]
        .map(|text| text.capacity())
    );
    let five = NonZeroU32::new(5).unwrap_or(NonZeroU32::MIN);
    println!(
        "{} {} {} {} {} {}",
        shown(5_u32),
        shown(&5_i32),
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
        "{:?}",
        [
            text.replace('-', "+"),
            text.replace("-", "+"),
            text.replace('-', "=="),
            text.replace("-b", ""),
            text.replace(|character: char| character == '-', "+"),
            text.replace(['a', 'b'], "xyz"),
            text.replacen('-', "+", 2)
        ]
        .map(|text| text.capacity())
    );
    println!(
        "{:?}",
        [
            "hello".to_uppercase(),
            "straße".to_uppercase(),
            "ΣΑΣ ΟΔΟΣ".to_lowercase(),
            "abcdefghijklmnopqrstuvwxyzß".to_uppercase(),
            "İ".to_lowercase()
        ]
        .map(|text| text.capacity())
    );
    println!(
        "{:?}",
        [
            String::from_utf8_lossy(b"clean").into_owned(),
            String::from_utf8_lossy(b"a\xffb\xe2\x82").into_owned(),
            "MiXeD".to_ascii_lowercase(),
            "MiXeD".to_ascii_uppercase()
        ]
        .map(|text| text.capacity())
    );
    println!(
        "{:?}",
        [
            ["ab", "c", "def"].join("--"),
            ["ab", "c"].concat(),
            [String::from("x"), String::from("yz")].join(" "),
            "ab".repeat(3),
            "".repeat(usize::MAX),
            "é".repeat(0)
        ]
        .map(|text| text.capacity())
    );
    let mut text = String::with_capacity(32);
    text.push_str("hello, world");
    text.truncate(10);
    let popped = text.pop();
    let removed = text.remove(0);
    text.retain(|character| character != 'l');
    let drained: String = text.drain(..2).collect();
    println!(
        "{} {popped:?} {removed:?} {drained} {}",
        text.capacity(),
        drained.capacity()
    );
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

pub fn main() {
    room();
    gathered();
    converted();
    remade();
    owned();
}

pub fn panic_case_string_capacity_overflow() {
    let mut string = String::new();
    string.reserve(usize::MAX);
}
