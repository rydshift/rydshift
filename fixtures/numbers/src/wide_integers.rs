// The 64- and 128-bit integers held as numbers: exact up to 2^53, their bounds exact too.

fn arithmetic(left: u64, right: u64) -> (u64, u64, u64, u64, u64) {
    (
        left + right,
        left - right,
        left * 3,
        left / right,
        left % right,
    )
}

fn signed(left: i64, right: i64) -> (i64, i64, i64, i64) {
    (left - right, left * right, left / right, left % right)
}

fn bits(left: u64, right: u64) -> (u64, u64, u64) {
    (left & right, left | right, left ^ right)
}

fn shifted(value: u64, amount: u32) -> (u64, u64) {
    (value << amount, value >> amount)
}

fn signed_shifted(value: i64, amount: u32) -> (i64, i64) {
    (value << amount, value >> amount)
}

fn wider(left: u128, right: i128) -> (u128, i128, u128) {
    (left * 4 + 1, right / 7, left >> 3)
}

fn casts(value: i64) -> (u32, u8, i32, f64) {
    (value as u32, value as u8, value as i32, value as f64)
}

pub fn main() {
    println!("{:?}", arithmetic(4_000_000_000_000, 300_000));
    println!("{:?}", signed(-9_000_000_000, 4_000));
    println!("{:?}", signed(9_007_199_254_740_991, -1));
    println!("{:?}", bits(0x1_0000_0000_00FF, 0x1_F000_0000_000F));
    println!("{:?}", shifted(1, 40));
    println!("{:?}", shifted(0xF_FFFF_FFFF, 12));
    println!("{:?}", signed_shifted(-1_099_511_627_776, 3));
    println!("{:?}", wider(1_000_000_000_000, -700_000_000_000));
    println!("{:?}", casts(0x12_3456_789A));
    println!("{:?} {}", casts(-5), 0x12_3456_789Ai64 as u64);
    println!("{} {}", !0x0F0F_0F0Fu64 >> 40, (1u64 << 60) >> 50);
    println!("{} {}", u64::MAX, u64::MIN);
    println!("{} {}", i64::MAX, i64::MIN);
    println!("{} {}", u128::MAX, i128::MIN);
    println!("{} {}", u64::MAX / 2 > 1 << 60, i64::MIN < -(1 << 60));
    println!(
        "{:?} {:?}",
        9_000_000_000_000u64.checked_add(1),
        u64::MAX.checked_add(1)
    );
    println!(
        "{} {}",
        u64::MAX.wrapping_add(1),
        0u64.wrapping_sub(1) == u64::MAX
    );
    println!("{:?}", 3_000_000_000i64.overflowing_mul(1_000));
    println!("{} {}", 1_000_000u64.pow(2), (-3i64).pow(3));
    println!(
        "{} {}",
        40_000_000_000u64.leading_zeros(),
        0x10_0000_0000u64.trailing_zeros()
    );
    println!(
        "{} {}",
        0xFF_FFFF_FFFFu64.count_ones(),
        (-1i64).unsigned_abs()
    );
    println!(
        "{:x} {:X} {:o} {:b}",
        0xABCD_EF01_2345u64, 255u64, 64u64, 5u128
    );
    println!("{:>20}|{:<12}|{:^9}", 123_456_789_012u64, -42i64, 7u128);
    println!("{:?}", "12345678901234".parse::<u64>());
    println!("{:?}", "-9007199254740991".parse::<i64>());
    println!("{:?}", "18446744073709551616".parse::<u64>().is_err());
    println!("{:?}", u32::try_from(5_000_000_000u64).is_err());
    println!("{:?}", u64::try_from(-1i64).is_err());
    println!("{}", u64::from(7u32) + u64::from(true));
    println!("{}", (-1i32) as u64 == u64::MAX);
}
