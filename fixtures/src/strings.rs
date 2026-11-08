use std::cmp::Ordering;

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
pub fn main() {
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
