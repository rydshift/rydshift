//! Bytes, owned numeric vectors, and other sequences across an island's boundary, short and
//! long. A long one makes the island grow its memory, under whatever was read of it before.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn sum(bytes: &[u8]) -> u32 {
    set_aside!();
    bytes.iter().map(|byte| u32::from(*byte)).sum()
}

fn reversed(bytes: Vec<u8>) -> Vec<u8> {
    set_aside!();
    bytes.into_iter().rev().collect()
}

fn filled(length: u32, seed: u8) -> Vec<u8> {
    set_aside!();
    (0..length)
        .map(|index| (index as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

fn checksum(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn doubled(numbers: &[u32]) -> Vec<u32> {
    set_aside!();
    numbers
        .iter()
        .map(|number| number.wrapping_mul(2))
        .collect()
}

fn reversed_numbers(mut numbers: Vec<u32>) -> Vec<u32> {
    set_aside!();
    numbers.reverse();
    numbers
}

fn widest(numbers: Vec<i64>) -> i64 {
    set_aside!();
    numbers.into_iter().max().unwrap_or(i64::MIN)
}

fn lengths(words: &[String]) -> Vec<u32> {
    set_aside!();
    words.iter().map(|word| word.len() as u32).collect()
}

fn words(text: &str) -> Vec<String> {
    set_aside!();
    text.split_whitespace().map(str::to_owned).collect()
}

fn flattened(rows: Vec<Vec<u16>>) -> Vec<u16> {
    set_aside!();
    rows.into_iter().flatten().collect()
}

fn chunked(numbers: &[u16], size: u32) -> Vec<Vec<u16>> {
    set_aside!();
    numbers
        .chunks(size.max(1) as usize)
        .map(<[u16]>::to_vec)
        .collect()
}

fn count_true(flags: &[bool]) -> u32 {
    set_aside!();
    flags.iter().filter(|flag| **flag).count() as u32
}

fn letters(text: &str) -> Vec<char> {
    set_aside!();
    text.chars().collect()
}

fn halves(numbers: Vec<f64>) -> Vec<f64> {
    set_aside!();
    numbers.into_iter().map(|number| number / 2.0).collect()
}

fn owned_borrow(numbers: &Vec<u8>) -> u32 {
    set_aside!();
    numbers.capacity().min(numbers.len()) as u32
}

pub fn main() {
    println!("sum: {} {}", sum(&[]), sum(&[1, 2, 3, 255]));
    println!(
        "reversed: {:?} {:?}",
        reversed(vec![1, 2, 3]),
        reversed(Vec::new())
    );
    println!("filled: {:?}", filled(10, 7));
    println!("checksum: {} {}", checksum(&[]), checksum(b"hello"));
    let megabytes = filled(3_000_000, 1);
    println!(
        "three megabytes: {} bytes, sum {}, checksum {}",
        megabytes.len(),
        sum(&megabytes),
        checksum(&megabytes)
    );
    let back = reversed(megabytes);
    println!(
        "and back: {} bytes, first {:?} last {:?}",
        back.len(),
        back.first(),
        back.last()
    );
    println!("after growing: {:?}", filled(4, 0));
    println!(
        "doubled: {:?}",
        doubled(&[0, 1, 0x7FFF_FFFF, 0x8000_0000, u32::MAX])
    );
    println!(
        "reversed numbers: {:?} {:?}",
        reversed_numbers(vec![0, 1, u32::MAX, 42]),
        reversed_numbers(Vec::new())
    );
    println!(
        "widest: {} {} {}",
        widest(vec![1, i64::MAX, -5]),
        widest(vec![i64::MIN + 1]),
        widest(Vec::new())
    );
    let named = vec![
        String::from("one"),
        String::new(),
        String::from("gr\u{fc}n"),
    ];
    println!("lengths: {:?}", lengths(&named));
    println!("words: {:?}", words("  the quick\tbrown\nfox  "));
    println!("no words: {:?}", words(""));
    println!(
        "flattened: {:?}",
        flattened(vec![vec![1, 2], Vec::new(), vec![3], vec![4, 5, 6]])
    );
    println!("chunked: {:?}", chunked(&[1, 2, 3, 4, 5], 2));
    println!("chunked by nothing: {:?}", chunked(&[1, 2], 0));
    println!("count true: {}", count_true(&[true, false, true, true]));
    println!("letters: {:?}", letters("a\u{e9}\u{1F600}"));
    println!(
        "halves: {:?}",
        halves(vec![1.0, -0.0, f64::INFINITY, 5e-324])
    );
    println!("owned borrow: {}", owned_borrow(&vec![1, 2, 3]));
}
