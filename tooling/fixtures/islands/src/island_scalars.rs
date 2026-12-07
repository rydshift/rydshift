//! Island functions that take and give one value of each kind that crosses as itself, a number
//! that is never zero and an exit code among them.

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

fn flip(flag: bool) -> bool {
    !through_memory!(flag)
}

fn scalar_of(letter: char) -> u32 {
    u32::from(through_memory!(letter))
}

fn letter_of(scalar: u32) -> char {
    char::from_u32(through_memory!(scalar)).unwrap_or('\u{FFFD}')
}

fn next_letter(letter: char) -> char {
    char::from_u32(u32::from(through_memory!(letter)) + 1).unwrap_or(letter)
}

fn bump_i8(value: i8) -> i8 {
    through_memory!(value).wrapping_add(1)
}

fn bump_u8(value: u8) -> u8 {
    through_memory!(value).wrapping_add(1)
}

fn bump_i16(value: i16) -> i16 {
    through_memory!(value).wrapping_add(1)
}

fn bump_u16(value: u16) -> u16 {
    through_memory!(value).wrapping_add(1)
}

fn bump_i32(value: i32) -> i32 {
    through_memory!(value).wrapping_add(1)
}

fn bump_u32(value: u32) -> u32 {
    through_memory!(value).wrapping_add(1)
}

fn is_large(value: u8) -> bool {
    through_memory!(value) > 200
}

fn is_negative(value: i8) -> bool {
    through_memory!(value) < 0
}

fn is_far(value: u16) -> bool {
    through_memory!(value) > 40_000
}

fn widen(value: i8) -> i32 {
    i32::from(through_memory!(value))
}

fn widen_unsigned(value: u16) -> u32 {
    u32::from(through_memory!(value))
}

fn low_byte(value: u32) -> u8 {
    through_memory!(value) as u8
}

fn low_signed_byte(value: i32) -> i8 {
    through_memory!(value) as i8
}

fn low_half(value: u32) -> u16 {
    through_memory!(value) as u16
}

fn low_signed_half(value: i32) -> i16 {
    through_memory!(value) as i16
}

fn high_bit() -> u32 {
    through_memory!(0x8000_0000_u32)
}

fn all_bits() -> u32 {
    through_memory!(u32::MAX)
}

fn lowest() -> i32 {
    through_memory!(i32::MIN)
}

fn nothing() {
    through_memory!(());
}

fn blend_narrow(flag: bool, letter: char, small: i8, byte: u8) -> u32 {
    let mut total = u32::from(through_memory!(flag));
    total = total.wrapping_mul(31).wrapping_add(u32::from(letter));
    total = total.wrapping_mul(31).wrapping_add(small as u32);
    total.wrapping_mul(31).wrapping_add(u32::from(byte))
}

fn blend_wide(short: i16, half: u16, whole: i32, word: u32) -> u32 {
    let mut total = through_memory!(short) as u32;
    total = total.wrapping_mul(31).wrapping_add(u32::from(half));
    total = total.wrapping_mul(31).wrapping_add(whole as u32);
    total.wrapping_mul(31).wrapping_add(word)
}

fn second_of_two(_: u32, value: u32) -> u32 {
    through_memory!(value)
}

fn rebound(mut value: u32) -> u32 {
    value += through_memory!(1);
    value
}

/// A number that is never zero, halved in the island and given back where the half is not
/// zero: it crosses as its integer both ways, and as one in an option.
/// An exit code the island makes of a status, crossed back as the status it holds.
fn exit_of(status: u8) -> std::process::ExitCode {
    std::process::ExitCode::from(through_memory!(status))
}

fn same_exit(code: std::process::ExitCode) -> std::process::ExitCode {
    through_memory!(code)
}

fn halved(value: std::num::NonZero<i32>) -> Option<std::num::NonZero<i32>> {
    std::num::NonZero::new(through_memory!(value).get() / 2)
}

pub fn main() {
    println!("flip: {} {}", flip(true), flip(false));
    for letter in [
        'a',
        '\0',
        '\u{E9}',
        '\u{D7FF}',
        '\u{E000}',
        '\u{1F600}',
        '\u{10FFFF}',
    ] {
        println!(
            "char {:?}: scalar {} next {:?}",
            letter,
            scalar_of(letter),
            next_letter(letter)
        );
    }
    for scalar in [
        0x41_u32,
        0xE9,
        0x1F600,
        0xD800,
        0xDFFF,
        0x10FFFF,
        0x110000,
        u32::MAX,
    ] {
        println!("scalar {}: char {:?}", scalar, letter_of(scalar));
    }
    for value in [i8::MIN, -1, 0, 1, i8::MAX] {
        println!(
            "i8 {}: bump {} negative {} widen {}",
            value,
            bump_i8(value),
            is_negative(value),
            widen(value)
        );
    }
    for value in [0_u8, 1, 127, 128, 200, 201, u8::MAX] {
        println!(
            "u8 {}: bump {} large {}",
            value,
            bump_u8(value),
            is_large(value)
        );
    }
    for value in [i16::MIN, -1, 0, 1, i16::MAX] {
        println!("i16 {}: bump {}", value, bump_i16(value));
    }
    for value in [0_u16, 1, 32_767, 32_768, 40_000, 40_001, u16::MAX] {
        println!(
            "u16 {}: bump {} far {} widen {}",
            value,
            bump_u16(value),
            is_far(value),
            widen_unsigned(value)
        );
    }
    for value in [i32::MIN, -1, 0, 1, i32::MAX] {
        println!(
            "i32 {}: bump {} low {} {}",
            value,
            bump_i32(value),
            low_signed_byte(value),
            low_signed_half(value)
        );
    }
    for value in [
        0_u32,
        1,
        255,
        256,
        0x7FFF_FFFF,
        0x8000_0000,
        0xFFFF_FF80,
        u32::MAX,
    ] {
        println!(
            "u32 {}: bump {} low {} {}",
            value,
            bump_u32(value),
            low_byte(value),
            low_half(value)
        );
    }
    println!("constants: {} {} {}", high_bit(), all_bits(), lowest());
    nothing();
    println!(
        "blend: {} {}",
        blend_narrow(true, '\u{1F600}', -7, 250),
        blend_wide(-30_000, 60_000, i32::MIN, u32::MAX)
    );
    println!(
        "blend of zeros: {} {}",
        blend_narrow(false, '\0', 0, 0),
        blend_wide(0, 0, 0, 0)
    );
    println!("second of two: {}", second_of_two(1, 2));
    println!("rebound: {}", rebound(41));
    for value in [i32::MIN, -3, 1, 9] {
        println!(
            "halved {value}: {:?}",
            std::num::NonZero::new(value).map(halved)
        );
    }
    println!(
        "exit codes: {:?} {:?} {} {}",
        exit_of(3),
        same_exit(std::process::ExitCode::FAILURE),
        same_exit(exit_of(255)) == std::process::ExitCode::from(255),
        same_exit(std::process::ExitCode::SUCCESS) == exit_of(1)
    );
}
