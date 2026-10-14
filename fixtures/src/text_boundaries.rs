//! Text at the edges of what JavaScript's strings hold differently: characters outside the
//! basic plane, which are two UTF-16 units and four UTF-8 bytes; combining marks; the
//! surrogate range a `char` never holds; lengths, indices and splits in bytes; and widths that
//! count characters.

pub fn main() {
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
