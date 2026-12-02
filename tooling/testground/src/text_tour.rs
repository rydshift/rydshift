//! Covers: fixtures::string_extend, fixtures::strings, fixtures::std_strings, fixtures::text_boundaries,
//! fixtures::text_case_mapping, fixtures::text_slicing_panics, fixtures::text_utf8_conversion.
//! Text: a string extended by each standard `Extend`, searched, split, trimmed and cased; char
//! classes, digits and UTF-8 lengths; char boundaries and the panics of slicing between them;
//! case mapping that changes length; UTF-8 conversion, lossy and checked; characters encoded
//! into a buffer of bytes.

use std::borrow::Cow;
use std::cmp::Ordering;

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

fn extend() {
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

pub fn panic_case_slice_char_boundary() {
    let text = "é";
    println!("{}", &text[0..1]);
}
pub fn comparison(left: &str, right: &str) -> Ordering {
    left.cmp(right)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "the borrowed array pattern is what this fixture covers"
)]
fn searches() {
    let text = "héllo wörld";
    println!("len = {:?}", text.len());
    println!("chars count = {:?}", text.chars().count());
    println!(
        "emoji reverse = {:?}",
        "a🦀é".chars().rev().collect::<String>()
    );
    println!(
        "char indices = {:?}",
        text.char_indices().collect::<Vec<_>>()
    );
    println!("bytes = {:?}", "éA".bytes().collect::<Vec<_>>());
    println!("ascii slice = {:?}", &"hello"[0..2]);
    println!("multibyte get bad = {:?}", "é".get(0..1));
    println!("multibyte get good = {:?}", "é".get(0..2));
    println!("find = {:?}", text.find("wörld"));
    println!("find char = {:?}", text.find('ö'));
    println!("rfind = {:?}", "ababa".rfind("ba"));
    println!("split = {:?}", "a,b,,c".split(',').collect::<Vec<_>>());
    println!(
        "split closure = {:?}",
        "a1b2c"
            .split(|character: char| character.is_ascii_digit())
            .collect::<Vec<_>>()
    );
    println!(
        "whitespace = {:?}",
        " a\t b\n c ".split_whitespace().collect::<Vec<_>>()
    );
    println!("lines = {:?}", "a\r\nb\nc\n".lines().collect::<Vec<_>>());
    println!("trim = {:?}", " \t hello \n".trim());
    println!("trim_start = {:?}", "  hello  ".trim_start());
    println!("trim_end = {:?}", "  hello  ".trim_end());
    println!("trim_matches = {:?}", "...hello...".trim_matches('.'));
    println!("strip prefix = {:?}", "foobar".strip_prefix("foo"));
    println!("strip suffix = {:?}", "foobar".strip_suffix("bar"));
    println!("replace = {:?}", "a-b-a".replace('a', "x"));
    println!("uppercase sharp s = {:?}", "straße".to_uppercase());
    println!("lowercase = {:?}", "ÉCOLE".to_lowercase());
    println!(
        "starts ends = {:?} {:?}",
        text.starts_with("hé"),
        text.ends_with("rld")
    );
    println!("contains string = {:?}", text.contains("llo"));
    println!("contains char = {:?}", text.contains('ö'));
    let character_choices = ['ö', 'x'];
    println!("find char array = {:?}", text.find(&character_choices));
    println!(
        "ends char slice = {:?}",
        "rustx".ends_with(&character_choices[..])
    );
    let mut visits = 0;
    let mut finds_uppercase = |character: char| {
        visits += 1;
        character.is_uppercase()
    };
    println!(
        "find borrowed closure = {:?}",
        "abCd".find(&mut finds_uppercase)
    );
    println!("borrowed closure visits = {visits}");
    let mut split_visits = 0;
    let mut splits_digit = |character: char| {
        split_visits += 1;
        character.is_ascii_digit()
    };
    println!(
        "split borrowed closure = {:?}",
        "a1b2".split(&mut splits_digit).collect::<Vec<_>>()
    );
    println!("split borrowed closure visits = {split_visits}");
    println!(
        "contains closure = {:?}",
        text.contains(|character: char| character.is_uppercase())
    );
    println!("ascii comparison = {:?}", "a" < "b");
    for pair in [("é", "z"), ("🦀", "é"), ("same", "same")] {
        println!("cmp {pair:?} = {:?}", comparison(pair.0, pair.1));
    }
    for character in ['A', 'é', '7', ' ', '\n'] {
        println!(
            "char classes {character:?} = {:?}",
            (
                character.is_alphabetic(),
                character.is_numeric(),
                character.is_alphanumeric(),
                character.is_whitespace(),
                character.is_uppercase(),
                character.is_lowercase()
            )
        );
    }
    println!("to_digit = {:?}", 'f'.to_digit(16));
    println!("to_digit invalid = {:?}", 'g'.to_digit(16));
    println!("from_digit = {:?}", char::from_digit(15, 16));
    println!("from_digit invalid = {:?}", char::from_digit(16, 16));
    let mut built = String::new();
    built.push_str("hello");
    built.push(' ');
    let crab = "🦀";
    built.push_str(crab);
    println!("built = {:?}", built);
    println!("format concat = {:?}", format!("{}:{}", "key", 7));
    println!("repeat = {:?}", "ab".repeat(3));
    println!("split_once some = {:?}", "key=value".split_once('='));
    println!("split_once none = {:?}", "key".split_once('='));
    println!("parse ok = {:?}", "42".parse::<i32>());
    println!("parse bad = {:?}", "four".parse::<i32>());
    println!("first byte = {:?}", "é".as_bytes()[0]);
    println!("char len utf8 = {:?} {:?}", 'a'.len_utf8(), '🦀'.len_utf8());
    println!(
        "ascii cases = {:?} {:?}",
        "Rust".to_ascii_uppercase(),
        "Rust".to_ascii_lowercase()
    );
    println!(
        "eq ignore ascii = {:?}",
        "Rust".eq_ignore_ascii_case("rUsT")
    );
}

fn methods() {
    let mut text = String::from("héllo wörld");
    text.insert_str(0, ">> ");
    println!("{text}");
    println!("{:?} {:?}", text.pop(), text.remove(0));
    text.retain(|character| character != 'l');
    println!("{text}");
    let tail = text.split_off(5);
    println!("[{text}] [{tail}]");
    let mut source = String::from("abcdefgh");
    let drained: String = source.drain(2..5).collect();
    println!("[{drained}] [{source}]");
    let mut empty = String::new();
    println!("{:?}", empty.pop());
    empty.push('z');
    println!("{}", empty.as_mut_str().len());
    println!(
        "{} {}",
        "xxabcxx".trim_start_matches('x'),
        "xxabcxx".trim_end_matches("xx")
    );
    println!(
        "{} {}",
        "123abc456".trim_start_matches(char::is_numeric),
        "123abc456".trim_end_matches(|character: char| character.is_ascii_digit())
    );
    println!(
        "{:?} {:?} {:?}",
        char::from_u32(0x41),
        char::from_u32(0xD800),
        std::char::from_u32(0x1F600)
    );
    println!(
        "{:?} {:?}",
        char::from_digit(7, 10),
        std::char::from_digit(11, 16)
    );
}

fn boundaries() {
    let text = String::from("a\u{e9}\u{1f980}z\u{301}");
    println!(
        "{} {} {:?}",
        text.len(),
        text.chars().count(),
        text.char_indices().collect::<Vec<_>>()
    );
    println!("{:?} {:?}", text.find('z'), text.find("\u{1f980}"));
    println!(
        "{:?} {:?} {:?}",
        text.get(0..1),
        text.get(1..3),
        text.get(3..5)
    );
    println!("{} {}", text.is_char_boundary(3), text.is_char_boundary(4));
    let (left, right) = text.split_at(7);
    println!("{left:?} {right:?}");
    println!(
        "{:?}",
        text.bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
    );
    println!("{:?}", text.chars().rev().collect::<String>());
    println!("[{text:>8}] [{text:<8}] [{text:^9}] [{text:.3}]");
    println!(
        "{:?}",
        text.char_indices()
            .map(|(index, character)| (index, character.len_utf8(), character.len_utf16()))
            .collect::<Vec<_>>()
    );
    let crab = '\u{1f980}';
    println!("{} {} {:x}", crab.len_utf8(), crab.len_utf16(), crab as u32);
    println!(
        "{:?} {:?} {:?}",
        char::from_u32(0xD7FF),
        char::from_u32(0xDFFF),
        char::from_u32(0xE000)
    );
    println!(
        "{:?} {:?}",
        char::from_u32(0x10_FFFF),
        char::from_u32(0x11_0000)
    );
    println!("{:?} {:?}", ('\u{D7FF}'..='\u{E000}').count(), char::MAX);
    let mut owned = String::with_capacity(1);
    owned.push(crab);
    owned.insert(0, '\u{e9}');
    owned.insert_str(2, "-+");
    println!("{owned:?} {} {:?}", owned.len(), owned.pop());
    owned.truncate(2);
    println!("{owned:?} {:?}", owned.remove(0));
    let words = "\u{1f980}a\u{1f980}b\u{1f980}";
    println!("{:?}", words.split('\u{1f980}').collect::<Vec<_>>());
    println!(
        "{:?}",
        words.split_terminator('\u{1f980}').collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        words.trim_matches('\u{1f980}'),
        words.strip_prefix('\u{1f980}')
    );
    println!("{:?}", words.replacen('\u{1f980}', "*", 2));
    println!(
        "{:?}",
        "\u{feff}x\u{a0}y\u{3000}"
            .split_whitespace()
            .collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        "A\u{301}".to_lowercase(),
        "\u{df}".to_uppercase()
    );
    println!("{:?}", "e\u{301}" == "\u{e9}");
    println!("{:?}", "\u{1f980}".cmp("\u{ffff}"));
    let mut sorted = vec!["\u{ffff}", "\u{1f980}", "z", "\u{e9}"];
    sorted.sort_unstable();
    println!("{sorted:?}");
}

pub fn panic_case_slice_inside_a_wide_character() {
    let text = String::from("a\u{1f980}");
    let end = text.len() - 1;
    println!("{}", &text[1..end]);
}

fn cases() {
    println!("{}", "straße".to_uppercase());
    println!("{}", "ﬁx".to_uppercase());
    println!(
        "{} {}",
        "İ".to_lowercase(),
        "İ".to_lowercase().chars().count()
    );
    println!("{}", "ΣΑΣ ΟΔΟΣ".to_lowercase());
    println!("{:?}", 'ß'.to_uppercase().collect::<String>());
    println!("{}", 'ǅ'.to_lowercase());
    println!(
        "{} {}",
        "Hello, Wörld".to_ascii_uppercase(),
        "ÀB".to_ascii_lowercase()
    );
    println!("{}", "ꞵ".to_uppercase());
    println!("{} {}", 'ﬀ'.is_lowercase(), 'Ⅻ'.is_uppercase());
    let mut changed = String::from("Rust Àb");
    changed.as_mut_str().make_ascii_uppercase();
    println!("{changed}");
    changed.as_mut_str().make_ascii_lowercase();
    println!("{changed}");
}

fn slicing() {
    let text = "héllo";
    println!("{} {} {}", &text[0..1], &text[1..3], &text[3..]);
    println!("{:?} {:?}", text.get(0..2), text.get(1..3));
    println!("{} {}", text.is_char_boundary(2), text.is_char_boundary(3));
}

pub fn panic_case_inside_a_character() {
    let text = "héllo";
    let end = text.find('l').map_or(0, |index| index - 1);
    println!("{}", &text[0..end]);
}

pub fn panic_case_past_the_end() {
    let text = "abc";
    let end = text.len() + 1;
    println!("{}", &text[..end]);
}

pub fn panic_case_start_after_end() {
    let text = "abcdef";
    let (start, end) = (text.len() - 2, 2);
    println!("{}", &text[start..end]);
}

fn describe(bytes: &[u8]) {
    match std::str::from_utf8(bytes) {
        Ok(text) => println!("{bytes:?}: ok {text:?} {}", text.len()),
        Err(error) => println!(
            "{bytes:?}: {error} (valid up to {}, length {:?}) {error:?}",
            error.valid_up_to(),
            error.error_len()
        ),
    }
}

fn utf8() {
    let cases: [&[u8]; 14] = [
        b"",
        b"plain",
        &[0xEF, 0xBB, 0xBF, b'a'],
        &[0xC3, 0xA9],
        &[0xE2, 0x82, 0xAC],
        &[0xF0, 0x9F, 0x98, 0x80],
        &[b'a', 0x80],
        &[b'a', 0xC3],
        &[0xE2, 0x82],
        &[0xE2, 0x41],
        &[0xE2, 0x82, 0x41],
        &[0xED, 0xA0, 0x80],
        &[0xF4, 0x90, 0x80, 0x80],
        &[0xC0, 0xAF],
    ];
    for bytes in cases {
        describe(bytes);
    }
    let owned = String::from_utf8(vec![0xEF, 0xBB, 0xBF, b'h', b'i']);
    match owned {
        Ok(text) => println!("owned {text:?} {}", text.chars().count()),
        Err(error) => println!("owned failed {error}"),
    }
    match String::from_utf8(vec![b'o', b'k', 0xFF, b'!']) {
        Ok(text) => println!("unexpected {text}"),
        Err(error) => {
            println!("{error} / {:?}", error.utf8_error());
            println!("{error:?}");
            let bytes = error.into_bytes();
            println!("given back {bytes:?}");
        }
    }
    let lossy = String::from_utf8_lossy(&[b'a', 0xFF, b'b', 0xE2, 0x82]);
    println!("lossy {lossy:?} {}", lossy.len());
    let clean = String::from_utf8_lossy(b"clean");
    println!("clean {clean}");
    let owned_clean: String = clean.into_owned();
    println!("owned {owned_clean}");
    // SAFETY: these byte sequences are valid UTF-8.
    let unchecked_borrowed = unsafe { std::str::from_utf8_unchecked(&[b'r', 0xC3, 0xA9]) };
    // SAFETY: these byte sequences are valid UTF-8.
    let unchecked_owned =
        unsafe { String::from_utf8_unchecked(vec![b'c', b'a', b'f', 0xC3, 0xA9]) };
    println!("unchecked {unchecked_borrowed:?} {unchecked_owned:?}");
    if let Err(error) = "12x".parse::<u8>() {
        println!("{error:?} {error:#?}");
    }
}

pub fn main() {
    extend();
    searches();
    methods();
    boundaries();
    cases();
    slicing();
    utf8();
    encoded();
}

/// Characters encoded as UTF-8 into a buffer, read back through the text the encoding lends and
/// written through it; the text an iterator of characters has left; and a slice of one value.
fn encoded() {
    let mut buffer = [0u8; 4];
    for character in ['a', '\u{e9}', '\u{20ac}', '\u{1f980}'] {
        let text = character.encode_utf8(&mut buffer);
        print!("{text} {} ", text.len());
        println!("{buffer:?}");
    }
    let mut longer = vec![b'.'; 6];
    let text = 'q'.encode_utf8(&mut longer[2..]);
    text.make_ascii_uppercase();
    print!("{text} ");
    println!("{longer:?}");
    let mut written = String::new();
    written.push_str('\u{df}'.encode_utf8(&mut [0; 4]));
    println!("{written}");

    let mut characters = "a\u{e9}\u{1f980}z".chars();
    println!("{:?}", characters.as_str());
    characters.next();
    characters.next_back();
    println!(
        "{:?} {:?}",
        characters.as_str(),
        characters.clone().as_str()
    );
    while characters.next().is_some() {}
    println!("{:?}", characters.as_str());

    let value = String::from("one");
    let slice = std::slice::from_ref(&value);
    println!("{slice:?} {}", slice.len());
}

pub fn panic_case_encode_into_a_short_buffer() {
    let mut buffer = [0u8; 1];
    println!("{}", '\u{df}'.encode_utf8(&mut buffer));
}
