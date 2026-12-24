//! Covers: fixtures_text_addresses::closure_text.
//! Text an island lends a closure of the program's lies where Rust's does: the pieces of a string of
//! the island's own start where the string does and are as far apart as there, an empty piece too,
//! and `{:p}` writes where a pointer to each lies; text it lends for longer than the call lies there
//! for as long as the program keeps it; text inside a value it lends, a pair, a row or a string's
//! buffer, lies where the island has it, as does text inside a pair it moves, a run inside a pair
//! it lends or moves, and the buffer of a vector or a string it moves, which stays there while it
//! grows within its capacity; and the pieces of text the program lent lie in that text.

/// A raw pointer computation the translators set aside, which keeps the function that holds it on
/// the island.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

/// Hands `see` each word of a string of the island's own, and gives where that string starts.
#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn own_words<See: FnMut(&str)>(mut see: See) -> usize {
    set_aside!();
    let owned = String::from("one  three");
    owned.split(' ').for_each(|word| see(word));
    owned.as_ptr().addr()
}

/// Hands `see` each word of text of the island's that lives for the run, and gives where it starts.
#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn static_words<See: FnMut(&'static str)>(mut see: See) -> usize {
    set_aside!();
    let words: &'static str = "alpha beta";
    words.split(' ').for_each(|word| see(word));
    words.as_ptr().addr()
}

/// Hands `see` a pair that holds a piece of a string of the island's, and gives where it starts.
fn pair_lent<See: FnMut(&(&str, u8))>(mut see: See) -> usize {
    set_aside!();
    let owned = String::from("xy");
    see(&(owned.get(1..).unwrap_or_default(), 7));
    owned.as_ptr().addr()
}

/// Hands `see` a pair, moved, that holds a piece of a string of the island's, and gives where the
/// string starts.
fn pair_moved<See: FnMut((&str, u8))>(mut see: See) -> usize {
    set_aside!();
    let owned = String::from("xyz");
    see((owned.get(2..).unwrap_or_default(), 4));
    owned.as_ptr().addr()
}

/// Hands `see` a pair that holds a part of a run of the island's, and gives where the run starts.
fn run_pair_lent<See: FnMut(&(&[u32], u8))>(mut see: See) -> usize {
    set_aside!();
    let numbers = [1_u32, 2, 3];
    see(&(numbers.get(1..).unwrap_or_default(), 5));
    numbers.as_ptr().addr()
}

/// Hands `see` a pair, moved, that holds a part of a run of the island's, and gives where the run
/// starts.
fn run_pair_moved<See: FnMut((&[u32], u8))>(mut see: See) -> usize {
    set_aside!();
    let numbers = [1_u32, 2, 3];
    see((numbers.get(2..).unwrap_or_default(), 6));
    numbers.as_ptr().addr()
}

/// Hands `see` the words of a string of the island's, and gives where it starts.
fn row_lent<See: FnMut(&[&str])>(mut see: See) -> usize {
    set_aside!();
    let owned = String::from("p q");
    let pieces: Vec<&str> = owned.split(' ').collect();
    see(pieces.as_slice());
    owned.as_ptr().addr()
}

/// Hands `see` a string of the island's, and gives where its buffer starts.
fn string_lent<See: FnMut(&String)>(mut see: See) -> usize {
    set_aside!();
    let owned = String::from("held");
    see(&owned);
    owned.as_ptr().addr()
}

/// Hands `see` a vector of the island's, moved, and gives where its buffer starts.
fn vector_moved<See: FnMut(Vec<u32>)>(mut see: See) -> usize {
    set_aside!();
    let mut numbers = Vec::with_capacity(4);
    numbers.extend([1_u32, 2]);
    let at = numbers.as_ptr().addr();
    see(numbers);
    at
}

/// Hands `see` a string of the island's, moved, and gives where its buffer starts.
fn string_moved<See: FnMut(String)>(mut see: See) -> usize {
    set_aside!();
    let mut text = String::with_capacity(8);
    text.push_str("moved");
    let at = text.as_ptr().addr();
    see(text);
    at
}

/// Hands `see` each word of `words`.
#[expect(
    clippy::redundant_closure,
    reason = "the fixture hands the library a closure of its own, which calls `see` with what it is lent"
)]
fn lent_words<See: FnMut(&str)>(words: &str, mut see: See) {
    set_aside!();
    words.split(' ').for_each(|word| see(word));
}

/// How far each lies from the first.
fn offsets(seen: &[usize]) -> Vec<usize> {
    let first = seen.first().copied().unwrap_or_default();
    offsets_from(seen, first)
}

/// How far each lies from `start`.
fn offsets_from(seen: &[usize], start: usize) -> Vec<usize> {
    seen.iter().map(|at| at.wrapping_sub(start)).collect()
}

pub fn main() {
    let mut seen = Vec::new();
    let mut written = Vec::new();
    let start = own_words(|word| {
        seen.push(address(word));
        let wide = format!(
            "Pointer {{ addr: {:#x}, metadata: {} }}",
            address(word),
            word.len()
        );
        written.push(format!("{word:p}") == wide);
        println!("word {word:?} {}", word.len());
    });
    println!("starts {}", seen.first() == Some(&start));
    println!("own {:?}", offsets(&seen));
    println!("written {written:?}");
    let mut kept = Vec::new();
    let start = static_words(|word| kept.push(word));
    let at: Vec<usize> = kept.iter().map(|word| address(*word)).collect();
    println!("kept {kept:?} {:?}", offsets_from(&at, start));
    let mut inside: (usize, u8) = (0, 0);
    let start = pair_lent(|pair| inside = (address(pair.0), pair.1));
    println!("pair {} {}", inside.0.wrapping_sub(start), inside.1);
    let start = pair_moved(|pair| inside = (address(pair.0), pair.1));
    println!("moved {} {}", inside.0.wrapping_sub(start), inside.1);
    let mut part: (usize, usize, u8) = (0, 0, 0);
    let start = run_pair_lent(|pair| part = (address(pair.0), pair.0.len(), pair.1));
    println!("run {} {} {}", part.0.wrapping_sub(start), part.1, part.2);
    let start = run_pair_moved(|pair| part = (address(pair.0), pair.0.len(), pair.1));
    println!(
        "moved run {} {} {}",
        part.0.wrapping_sub(start),
        part.1,
        part.2
    );
    let mut elements = Vec::new();
    let start = row_lent(|row| elements.extend(row.iter().map(|piece| address(*piece))));
    println!("row {:?}", offsets_from(&elements, start));
    let mut buffer = 0;
    let start = string_lent(|string| buffer = address(string.as_str()));
    println!("string {}", buffer == start);
    let mut buffers: (usize, usize, usize) = (0, 0, 0);
    let start = vector_moved(|mut numbers| {
        let first = numbers.as_ptr().addr();
        let apart = numbers
            .get(1)
            .map_or(0, |second| address(second).wrapping_sub(first));
        numbers.push(3);
        buffers = (first, apart, numbers.as_ptr().addr());
        println!("vector {numbers:?} {}", numbers.capacity());
    });
    println!(
        "vector moved {} {} {}",
        buffers.0 == start,
        buffers.1,
        buffers.2 == start
    );
    let start = string_moved(|mut text| {
        let first = text.as_str().as_ptr().addr();
        text.push('!');
        buffers = (first, text.len(), text.as_ptr().addr());
        println!("text {text:?} {}", text.capacity());
    });
    println!(
        "string moved {} {} {}",
        buffers.0 == start,
        buffers.1,
        buffers.2 == start
    );
    let text = String::from("one two");
    seen.clear();
    lent_words(&text, |word| seen.push(address(word)));
    println!("lent {:?}", offsets_from(&seen, address(text.as_str())));
    let literal = "six ten";
    seen.clear();
    lent_words(literal, |word| seen.push(address(word)));
    println!("literal {:?}", offsets_from(&seen, address(literal)));
}
