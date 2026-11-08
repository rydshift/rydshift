//! Tuples, arrays and 128-bit integers across an island's boundary. A tuple is its fields
//! in order, an array its elements, and neither has a length of its own on the way.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn swapped(pair: (u8, String)) -> (String, u8) {
    set_aside!();
    (pair.1, pair.0)
}

fn sum_of(triple: &(i32, i64, u16)) -> i64 {
    set_aside!();
    i64::from(triple.0) + triple.1 + i64::from(triple.2)
}

fn divided(dividend: u32, divisor: u32) -> (u32, u32) {
    set_aside!();
    (dividend / divisor, dividend % divisor)
}

fn nested(value: ((bool, char), (u8, (i16, String)))) -> (String, (i16, u8), char, bool) {
    set_aside!();
    let ((flag, letter), (byte, (short, text))) = value;
    (text, (short, byte), letter, flag)
}

fn eight(value: (u8, u8, u8, u8, u8, u8, u8, u8)) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
    set_aside!();
    (
        value.7, value.6, value.5, value.4, value.3, value.2, value.1, value.0,
    )
}

fn with_unit(value: ((), u8, ())) -> (u8, ()) {
    set_aside!();
    (value.1 + 1, value.2)
}

fn single(value: (String,)) -> (u32,) {
    set_aside!();
    (value.0.len() as u32,)
}

fn rotated(values: [u8; 4]) -> [u8; 4] {
    set_aside!();
    [values[3], values[0], values[1], values[2]]
}

fn total(values: &[u32; 5]) -> u32 {
    set_aside!();
    values.iter().sum()
}

fn grid(rows: [[u16; 2]; 3]) -> [[u16; 3]; 2] {
    set_aside!();
    [
        [rows[0][0], rows[1][0], rows[2][0]],
        [rows[0][1], rows[1][1], rows[2][1]],
    ]
}

fn names(count: u8) -> [String; 3] {
    set_aside!();
    [
        format!("first of {count}"),
        String::new(),
        "\u{1F600}".to_owned(),
    ]
}

fn none() -> [u8; 0] {
    set_aside!();
    []
}

fn pairs(values: [(u8, bool); 2]) -> Vec<(bool, u8)> {
    set_aside!();
    values.iter().map(|(byte, flag)| (*flag, *byte)).collect()
}

fn squared(value: u128) -> u128 {
    set_aside!();
    value.wrapping_mul(value)
}

fn negated(value: i128) -> i128 {
    set_aside!();
    value.wrapping_neg()
}

fn widened(value: u64) -> (u128, i128) {
    set_aside!();
    (u128::from(value) << 64, -i128::from(value))
}

pub fn main() {
    println!("swapped: {:?}", swapped((7, String::from("seven"))));
    println!("sum of: {}", sum_of(&(i32::MIN, i64::MAX, u16::MAX)));
    println!("divided: {:?}", divided(17, 5));
    println!(
        "nested: {:?}",
        nested(((true, '\u{e9}'), (9, (-3, String::from("deep")))))
    );
    println!("eight: {:?}", eight((1, 2, 3, 4, 5, 6, 7, 8)));
    println!("with unit: {:?}", with_unit(((), 41, ())));
    println!("single: {:?}", single((String::from("four"),)));
    println!("rotated: {:?}", rotated([1, 2, 3, 4]));
    println!("total: {}", total(&[1, 2, 3, 4, u32::MAX - 10]));
    println!("grid: {:?}", grid([[1, 2], [3, 4], [5, 6]]));
    println!("names: {:?}", names(3));
    println!("none: {:?}", none());
    println!("pairs: {:?}", pairs([(1, true), (2, false)]));
    for value in [0_u128, 1, u128::from(u64::MAX), u128::MAX, 1 << 127] {
        println!("u128 {}: squared {}", value, squared(value));
    }
    for value in [0_i128, 1, -1, i128::MAX, i128::MIN, -(1 << 64)] {
        println!("i128 {}: negated {}", value, negated(value));
    }
    println!("widened: {:?} {:?}", widened(0), widened(u64::MAX));
    let (quotient, remainder) = divided(100, 7);
    println!("taken apart: {quotient} {remainder}");
}

pub fn panic_case_division_by_zero() {
    divided(1, 0);
}
