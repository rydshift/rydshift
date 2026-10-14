//! Island functions that take and give 64-bit integers, which are big integers in the
//! generated code.

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

fn bump(value: i64) -> i64 {
    through_memory!(value).wrapping_add(1)
}

fn bump_unsigned(value: u64) -> u64 {
    through_memory!(value).wrapping_add(1)
}

fn negate(value: i64) -> i64 {
    through_memory!(value).wrapping_neg()
}

fn high_half(value: u64) -> u32 {
    (through_memory!(value) >> 32) as u32
}

fn low_half(value: u64) -> u32 {
    through_memory!(value) as u32
}

fn join(high: u32, low: u32) -> u64 {
    (u64::from(through_memory!(high)) << 32) | u64::from(low)
}

fn is_past_signed(value: u64) -> bool {
    through_memory!(value) > i64::MAX as u64
}

fn is_negative(value: i64) -> bool {
    through_memory!(value) < 0
}

fn widen(value: i32) -> i64 {
    i64::from(through_memory!(value))
}

fn widen_unsigned(value: u32) -> u64 {
    u64::from(through_memory!(value))
}

fn as_unsigned(value: i64) -> u64 {
    through_memory!(value) as u64
}

fn as_signed(value: u64) -> i64 {
    through_memory!(value) as i64
}

fn multiply(left: u64, right: u64) -> u64 {
    through_memory!(left).wrapping_mul(right)
}

fn sum(first: i64, second: u8, third: u64, fourth: i32) -> i64 {
    through_memory!(first)
        .wrapping_add(i64::from(second))
        .wrapping_add(third as i64)
        .wrapping_add(i64::from(fourth))
}

fn largest() -> u64 {
    through_memory!(u64::MAX)
}

fn lowest() -> i64 {
    through_memory!(i64::MIN)
}

pub fn main() {
    let signed = [
        i64::MIN,
        i64::MIN + 1,
        -9_007_199_254_740_993,
        -9_007_199_254_740_992,
        -1,
        0,
        1,
        9_007_199_254_740_991,
        9_007_199_254_740_992,
        9_007_199_254_740_993,
        i64::MAX - 1,
        i64::MAX,
    ];
    for value in signed {
        println!(
            "i64 {}: bump {} negate {} negative {} unsigned {}",
            value,
            bump(value),
            negate(value),
            is_negative(value),
            as_unsigned(value)
        );
    }
    let unsigned = [
        0_u64,
        1,
        0xFFFF_FFFF,
        0x1_0000_0000,
        9_007_199_254_740_992,
        9_007_199_254_740_993,
        0x7FFF_FFFF_FFFF_FFFF,
        0x8000_0000_0000_0000,
        0x8000_0000_0000_0001,
        u64::MAX - 1,
        u64::MAX,
    ];
    for value in unsigned {
        println!(
            "u64 {}: bump {} halves {} {} past {} signed {}",
            value,
            bump_unsigned(value),
            high_half(value),
            low_half(value),
            is_past_signed(value),
            as_signed(value)
        );
    }
    println!(
        "join: {} {} {}",
        join(0, 0),
        join(u32::MAX, u32::MAX),
        join(0x8000_0000, 1)
    );
    println!(
        "widen: {} {} {} {}",
        widen(i32::MIN),
        widen(i32::MAX),
        widen_unsigned(0),
        widen_unsigned(u32::MAX)
    );
    println!(
        "multiply: {} {}",
        multiply(0xFFFF_FFFF, 0xFFFF_FFFF),
        multiply(u64::MAX, u64::MAX)
    );
    println!(
        "sum: {} {}",
        sum(i64::MAX, 255, u64::MAX, i32::MIN),
        sum(-1, 0, 0, 1)
    );
    println!("constants: {} {}", largest(), lowest());
}
