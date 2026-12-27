//! Covers: fixtures_numbers::narrow_operators, fixtures_numbers::wide_integers,
//! fixtures_numbers::standard_library, fixtures_numbers::wide_crossings.
//! Integers held as numbers with JavaScript's operators: the widths to 32 bits, every result in
//! range; the 64- and 128-bit ones exact to 2^53 with their bounds exact too, through every
//! operator, cast, format and parse; and the standard library given and giving the wide ones,
//! which it holds as bigints, in maps, ranges, durations, sums and sorts.

use std::collections::{BTreeMap, HashMap};
use std::num::NonZero;
use std::ops::Add;
use std::time::Duration;

fn narrow(dividend: i32, divisor: i32, left: u32, right: u32, small: u8, by: u8) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?}",
        (dividend / divisor, dividend % divisor),
        (left & right, left | right, left ^ right, !left),
        (left << 3, left >> 3, (dividend << 2), dividend >> 1),
        (small + by, small - by, small * 2, small / by, small % by),
        -(dividend as i16),
    )
}

fn compound(mut total: i32, values: &[i32]) -> i32 {
    for value in values {
        total += value;
        total *= 2;
        total -= 1;
        total /= 3;
    }
    total
}

fn sums(left: u64, right: u64) -> (u64, u64, u64, u64, u64) {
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

fn masks(left: u64, right: u64) -> (u64, u64, u64) {
    (left & right, left | right, left ^ right)
}

fn shifted(value: u64, amount: u32) -> (u64, u64) {
    (value << amount, value >> amount)
}

fn signed_shifted(value: i64, amount: u32) -> (i64, i64) {
    (value << amount, value >> amount)
}

fn casts(value: i64) -> (u32, u8, i32, f64) {
    (value as u32, value as u8, value as i32, value as f64)
}

fn total<T: Add<Output = T> + Copy>(values: &[T], start: T) -> T {
    values.iter().fold(start, |sum, value| sum + *value)
}

pub fn main() {
    for (dividend, divisor) in [(7, 2), (-7, 2), (7, -2), (-7, -2), (1, 5)] {
        println!(
            "{}",
            narrow(dividend, divisor, 0x8000_0001, 0xF000_000F, 100, 7)
        );
    }
    println!(
        "{} {:?} {:?}",
        compound(10, &[1, -2, 300, -4000]),
        (1_u32 << 31, 0x8000_0000_u32 >> 31),
        (-8_i32 << 1, 1_i32 << 30)
    );
    println!(
        "{} {} {} {} {} {} {} {}",
        i32::MAX,
        i32::MIN,
        i32::MAX - 1,
        i32::MIN + 1,
        u32::MAX,
        0_u8.wrapping_sub(1),
        250_u8.checked_add(10).is_none(),
        -(-32767_i16)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        sums(4_000_000_000_000, 300_000),
        signed(-9_000_000_000, 4_000),
        signed(9_007_199_254_740_991, -1),
        masks(0x1_0000_0000_00FF, 0x1_F000_0000_000F)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        shifted(1, 40),
        shifted(0xF_FFFF_FFFF, 12),
        casts(0x12_3456_789A),
        casts(-5)
    );
    println!(
        "{:?} {:?} {}",
        (
            1_000_000_000_000_u128 * 4 + 1,
            -700_000_000_000_i128 / 7,
            1_000_000_000_000_u128 >> 3
        ),
        signed_shifted(-1_099_511_627_776, 3),
        0x12_3456_789A_i64 as u64
    );
    println!(
        "{} {} {} {} {} {}",
        u64::MAX,
        u64::MIN,
        i64::MAX,
        i64::MIN,
        u128::MAX,
        i128::MIN
    );
    println!(
        "{} {} {} {}",
        !0x0F0F_0F0F_u64 >> 40,
        (1_u64 << 60) >> 50,
        u64::MAX / 2 > 1 << 60,
        i64::MIN < -(1 << 60)
    );
    println!(
        "{:?} {:?} {} {} {:?}",
        9_000_000_000_000_u64.checked_add(1),
        u64::MAX.checked_add(1),
        u64::MAX.wrapping_add(1),
        0_u64.wrapping_sub(1) == u64::MAX,
        3_000_000_000_i64.overflowing_mul(1_000)
    );
    println!(
        "{} {} {} {} {} {}",
        1_000_000_u64.pow(2),
        (-3_i64).pow(3),
        40_000_000_000_u64.leading_zeros(),
        0x10_0000_0000_u64.trailing_zeros(),
        0xFF_FFFF_FFFF_u64.count_ones(),
        (-1_i64).unsigned_abs()
    );
    println!(
        "{:?} {:?} {:?}",
        [0_u8, 127, 128, 255].map(u8::cast_signed),
        [i32::MIN, -1, i32::MAX].map(i32::cast_unsigned),
        (
            u64::MAX.cast_signed(),
            i64::MIN.cast_unsigned(),
            (1_u64 << 60).cast_signed(),
            u128::MAX.cast_signed(),
            i128::MIN.cast_unsigned(),
            usize::MAX.cast_signed(),
            (-1_isize).cast_unsigned(),
        )
    );
    println!(
        "{:?}",
        (
            7_u32 as usize,
            -7_i32 as isize,
            u64::MAX as usize,
            usize::MAX.wrapping_add(1),
            7_usize.checked_sub(8),
            5_usize.pow(3),
            usize::MAX.count_ones(),
            (1_usize << 40) as isize,
            -1_i8 as i64,
        )
    );
    println!(
        "{:?} {:?}",
        NonZero::new(u16::MAX).map(NonZero::<u16>::cast_signed),
        NonZero::new(-1_i64).map(|held| held.cast_unsigned())
    );
    println!(
        "{:x} {:X} {:o} {:b} {:>20}|{:<12}|{:^9}",
        0xABCD_EF01_2345_u64, 255_u64, 64_u64, 5_u128, 123_456_789_012_u64, -42_i64, 7_u128
    );
    println!(
        "{:?} {:?} {} {} {}",
        "12345678901234".parse::<u64>(),
        "-9007199254740991".parse::<i64>(),
        "18446744073709551616".parse::<u64>().is_err(),
        u32::try_from(5_000_000_000_u64).is_err(),
        u64::try_from(-1_i64).is_err()
    );
    println!(
        "{} {}",
        u64::from(7_u32) + u64::from(true),
        (-1_i32) as u64 == u64::MAX
    );
    let mut balances: HashMap<u64, i64> = HashMap::new();
    for (account, change) in [(9_000_000_001_u64, 50_i64), (12, -7), (9_000_000_001, -20)] {
        *balances.entry(account).or_insert(0) += change;
    }
    let mut accounts: Vec<(&u64, &i64)> = balances.iter().collect();
    accounts.sort();
    let ordered = BTreeMap::from([
        (-4_000_000_000_i64, "low"),
        (4_000_000_000, "high"),
        (0, "zero"),
    ]);
    println!("{accounts:?} {ordered:?} {:?}", ordered.range(-1..).next());
    let duration = Duration::from_secs(90_061) + Duration::from_millis(1_500);
    println!(
        "{} {} {} {:?}",
        duration.as_secs(),
        duration.as_millis(),
        duration.subsec_nanos(),
        Duration::from_micros(2_500_000_000)
    );
    println!(
        "{} {} {:?}",
        (1..=20_u64).sum::<u64>(),
        (1..=15_u64).product::<u64>(),
        (0..10_u64)
            .filter(|value| value % 3 == 0)
            .map(|value| value * 1_000_000_000)
            .collect::<Vec<u64>>()
    );
    println!(
        "{} {} {} {:?} {:?}",
        (0..5_i128).rev().map(|value| value * -3).sum::<i128>(),
        total(&[1_000_000_000_000_u64, 2, 3], 0),
        total(&[-1_i64, -2], 10),
        [3_u128, 90, 7].iter().max(),
        [0_i64; 0].iter().max()
    );
    let bits = 1.5_f64.to_bits();
    println!(
        "{} {} {} {}",
        bits >> 52,
        f64::from_bits(bits),
        u64::from_str_radix("ffff", 16).unwrap_or(0),
        i64::from(-3_i8).abs()
    );
    let mut keyed = vec![3_u64, 1, 2];
    keyed.sort_by_key(|value| *value * 1_000_000_000);
    let zipped: Vec<_> = [1_u64, 2]
        .into_iter()
        .zip([10_u64, 20])
        .zip([100_u64, 200])
        .zip([1_000_u64, 2_000])
        .collect();
    println!("{keyed:?} {zipped:?}");
}
