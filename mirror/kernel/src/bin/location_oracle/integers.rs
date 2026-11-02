//! The integer operations that overflow inside the library: sums and products through the
//! iterator traits, `pow`, `abs` and `next_power_of_two`, at every width.
use std::io;

use super::record_caught;

fn generic_sum<Value: std::iter::Sum<Value>>(values: [Value; 2]) -> Value {
    values.into_iter().sum()
}

fn generic_product<Value: std::iter::Product<Value>>(values: [Value; 2]) -> Value {
    values.into_iter().product()
}

macro_rules! signed_integer_sites {
    ($ty:ty, $sum:literal, $product:literal, $pow:literal, $abs:literal) => {{
        record_caught($sum, || {
            let _value = generic_sum([<$ty>::MAX, 1]);
        })?;
        record_caught($product, || {
            let _value = generic_product([<$ty>::MAX, 2]);
        })?;
        record_caught($pow, || {
            let _value = (2 as $ty).pow(<$ty>::BITS - 1);
        })?;
        record_caught($abs, || {
            let _value = <$ty>::MIN.abs();
        })?;
    }};
}

macro_rules! unsigned_integer_sites {
    ($ty:ty, $sum:literal, $product:literal, $pow:literal, $next:literal) => {{
        record_caught($sum, || {
            let _value = generic_sum([<$ty>::MAX, 1]);
        })?;
        record_caught($product, || {
            let _value = generic_product([<$ty>::MAX, 2]);
        })?;
        record_caught($pow, || {
            let _value = (2 as $ty).pow(<$ty>::BITS);
        })?;
        record_caught($next, || {
            let _value = <$ty>::MAX.next_power_of_two();
        })?;
    }};
}

pub(super) fn record_sites() -> io::Result<()> {
    signed_integer_sites!(
        i8,
        "integerSumI8Overflow",
        "integerProductI8Overflow",
        "integerPowI8Overflow",
        "integerAbsI8Overflow"
    );
    signed_integer_sites!(
        i16,
        "integerSumI16Overflow",
        "integerProductI16Overflow",
        "integerPowI16Overflow",
        "integerAbsI16Overflow"
    );
    signed_integer_sites!(
        i32,
        "integerSumI32Overflow",
        "integerProductI32Overflow",
        "integerPowI32Overflow",
        "integerAbsI32Overflow"
    );
    signed_integer_sites!(
        i64,
        "integerSumI64Overflow",
        "integerProductI64Overflow",
        "integerPowI64Overflow",
        "integerAbsI64Overflow"
    );
    signed_integer_sites!(
        i128,
        "integerSumI128Overflow",
        "integerProductI128Overflow",
        "integerPowI128Overflow",
        "integerAbsI128Overflow"
    );
    signed_integer_sites!(
        isize,
        "integerSumIsizeOverflow",
        "integerProductIsizeOverflow",
        "integerPowIsizeOverflow",
        "integerAbsIsizeOverflow"
    );
    unsigned_integer_sites!(
        u8,
        "integerSumU8Overflow",
        "integerProductU8Overflow",
        "integerPowU8Overflow",
        "integerNextPowerOfTwoU8Overflow"
    );
    unsigned_integer_sites!(
        u16,
        "integerSumU16Overflow",
        "integerProductU16Overflow",
        "integerPowU16Overflow",
        "integerNextPowerOfTwoU16Overflow"
    );
    unsigned_integer_sites!(
        u32,
        "integerSumU32Overflow",
        "integerProductU32Overflow",
        "integerPowU32Overflow",
        "integerNextPowerOfTwoU32Overflow"
    );
    unsigned_integer_sites!(
        u64,
        "integerSumU64Overflow",
        "integerProductU64Overflow",
        "integerPowU64Overflow",
        "integerNextPowerOfTwoU64Overflow"
    );
    unsigned_integer_sites!(
        u128,
        "integerSumU128Overflow",
        "integerProductU128Overflow",
        "integerPowU128Overflow",
        "integerNextPowerOfTwoU128Overflow"
    );
    unsigned_integer_sites!(
        usize,
        "integerSumUsizeOverflow",
        "integerProductUsizeOverflow",
        "integerPowUsizeOverflow",
        "integerNextPowerOfTwoUsizeOverflow"
    );
    Ok(())
}
