//! Const parameters of every scalar type, given values that are negative, at the edges of their
//! type, wide and not numbers at all, to functions, methods and types.

struct Scaled<const FACTOR: i8>;

impl<const FACTOR: i8> Scaled<FACTOR> {
    fn apply(&self, value: i32) -> i32 {
        value * i32::from(FACTOR)
    }
}

fn byte<const N: u8>() -> u8 {
    N
}

fn signed<const N: i16>() -> i16 {
    N
}

fn wide<const N: u64>() -> u64 {
    N
}

fn widest<const N: i128>() -> i128 {
    N
}

fn flag<const ON: bool>() -> &'static str {
    if ON { "on" } else { "off" }
}

fn letter<const C: char>() -> char {
    C
}

fn forwarded<const N: u8>() -> u16 {
    u16::from(byte::<N>()) + 1
}

pub fn main() {
    println!("{} {} {}", byte::<3>(), byte::<255>(), forwarded::<255>());
    println!("{} {}", signed::<{ -32768 }>(), signed::<7>());
    println!("{} {}", wide::<{ u64::MAX }>(), widest::<{ i128::MIN }>());
    println!("{} {}", flag::<true>(), flag::<false>());
    println!("{} {}", letter::<'z'>(), letter::<'\u{1f980}'>());
    println!("{} {}", Scaled::<{ -3 }>.apply(5), Scaled::<127>.apply(2));
}
