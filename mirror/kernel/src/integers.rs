//! Rust's integer arithmetic, bit operations, casts and formatting, exported for the oracle that
//! compares the runtime's against them. Every export takes its operands as the low and high
//! halves of 128 bits, read as the export's type, and answers with the length of what Rust's
//! `Debug` writes of the result.

use crate::output::{answer, debug};

/// The 128 bits whose halves are `low` and `high`.
fn bits(low: u64, high: u64) -> u128 {
    u128::from(high) << 64 | u128::from(low)
}

macro_rules! same {
    ($int:ident, $($method:ident),* $(,)?) => {
        $(
            paste_export!($int, $method, (left_low: u64, left_high: u64, right_low: u64, right_high: u64) => {
                let left = bits(left_low, left_high) as $int;
                let right = bits(right_low, right_high) as $int;
                debug(left.$method(right))
            });
        )*
    };
}

macro_rules! counted {
    ($int:ident, $($method:ident),* $(,)?) => {
        $(
            paste_export!($int, $method, (left_low: u64, left_high: u64, right_low: u64, _right_high: u64) => {
                let left = bits(left_low, left_high) as $int;
                debug(left.$method(right_low as u32))
            });
        )*
    };
}

macro_rules! unary {
    ($int:ident, $($method:ident),* $(,)?) => {
        $(
            paste_export!($int, $method, (low: u64, high: u64) => {
                debug((bits(low, high) as $int).$method())
            });
        )*
    };
}

/// `kernel_<int>_<method>`, an export of the C ABI.
macro_rules! paste_export {
    ($int:ident, $method:ident, ($($parameter:ident: $type:ty),*) => $body:block) => {
        const _: () = {
            #[unsafe(export_name = concat!("kernel_", stringify!($int), "_", stringify!($method)))]
            extern "C" fn export($($parameter: $type),*) -> u32 $body
        };
    };
}

macro_rules! every_integer {
    ($int:ident) => {
        same!(
            $int,
            checked_add, checked_sub, checked_mul, checked_div, checked_rem,
            checked_div_euclid, checked_rem_euclid,
            wrapping_add, wrapping_sub, wrapping_mul, wrapping_div, wrapping_rem,
            saturating_add, saturating_sub, saturating_mul, saturating_div,
            overflowing_add, overflowing_sub, overflowing_mul, overflowing_div, overflowing_rem,
            div_euclid, rem_euclid, abs_diff, min, max,
        );
        counted!(
            $int,
            checked_pow, wrapping_pow, saturating_pow, overflowing_pow,
            checked_shl, checked_shr, wrapping_shl, wrapping_shr, overflowing_shl, overflowing_shr,
            rotate_left, rotate_right,
        );
        unary!(
            $int,
            count_ones, count_zeros, leading_zeros, trailing_zeros, leading_ones, trailing_ones,
            swap_bytes, reverse_bits, checked_neg, wrapping_neg, overflowing_neg,
            checked_ilog2, checked_ilog10, isqrt,
        );
        paste_export!($int, format, (low: u64, high: u64) => {
            let value = bits(low, high) as $int;
            answer(format!("{value} {value:x} {value:X} {value:o} {value:b} {value:#x} {value:e} {value:+} {value:>45} {value:045}"))
        });
        paste_export!($int, parse, (low: u64, high: u64) => {
            let value = bits(low, high) as $int;
            debug((
                <$int>::from_str_radix(&format!("{value:x}"), 16),
                <$int>::from_str_radix(&format!("{value:o}"), 8),
                format!("{value}").parse::<$int>(),
            ))
        });
        paste_export!($int, cast, (low: u64, high: u64) => {
            let value = bits(low, high) as $int;
            debug((
                value as i8, value as u8, value as i16, value as u16, value as i32, value as u32,
                value as i64, value as u64, value as i128, value as u128, value as f32, value as f64,
            ))
        });
    };
}

macro_rules! signed {
    ($int:ident) => {
        unary!(
            $int,
            checked_abs,
            wrapping_abs,
            overflowing_abs,
            unsigned_abs,
            signum,
            checked_isqrt,
        );
    };
}

macro_rules! unsigned {
    ($int:ident) => {
        unary!($int, is_power_of_two, checked_next_power_of_two);
        same!($int, is_multiple_of);
    };
}

every_integer!(i8);
every_integer!(u8);
every_integer!(i16);
every_integer!(u16);
every_integer!(i32);
every_integer!(u32);
every_integer!(i64);
every_integer!(u64);
every_integer!(i128);
every_integer!(u128);
signed!(i8);
signed!(i16);
signed!(i32);
signed!(i64);
signed!(i128);
unsigned!(u8);
unsigned!(u16);
unsigned!(u32);
unsigned!(u64);
unsigned!(u128);

/// A float cast to every integer type, which saturates and sends NaN to zero.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_cast(value: f64) -> u32 {
    debug((
        value as i8,
        value as u8,
        value as i16,
        value as u16,
        value as i32,
        value as u32,
        value as i64,
        value as u64,
        value as i128,
        value as u128,
        value as f32,
    ))
}
