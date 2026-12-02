pub fn arithmetic(left: i32, right: i32) -> (i32, i32, i32) {
    (left / right, left % right, left.rem_euclid(right))
}

fn pointed_value() -> i32 {
    3
}

pub fn panic_case_add_overflow() {
    let maximum = std::hint::black_box(u8::MAX);
    println!("{}", maximum + 1);
}
pub fn panic_case_division_by_zero() {
    let zero = std::hint::black_box(0);
    println!("{}", 1 / zero);
}

/// Whether generic code reads one address of a function pointer of its own parameter's type
/// however often it reads it.
#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "the fixture holds function-pointer identity behavior"
)]
fn generic_address<T>(function: fn(T) -> T) -> (bool, bool, bool) {
    let same = function;
    (
        function as usize == same as usize,
        function == same,
        std::ptr::fn_addr_eq(function, same),
    )
}

fn kept<T>(value: T) -> T {
    value
}

#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "the fixture holds function-pointer identity behavior"
)]
pub fn main() {
    let function: fn() -> i32 = pointed_value;
    let same = function;
    let first_address = function as usize;
    let second_address = function as usize;
    println!(
        "function pointer address = {:?}",
        (first_address != 0, first_address == second_address)
    );
    println!(
        "function pointer identity = {:?}",
        (
            function == same,
            function != same,
            std::ptr::fn_addr_eq(function, same)
        )
    );
    println!(
        "generic function pointer identity = {:?}",
        generic_address::<i32>(kept)
    );
    for pair in [(7, 2), (-7, 2), (7, -2)] {
        println!("arithmetic({pair:?}) = {:?}", arithmetic(pair.0, pair.1));
    }
    println!("7 / 2 = {:?}", 7i32 / 2);
    println!("-7 / 2 = {:?}", -7i32 / 2);
    println!("-7 % 2 = {:?}", -7i32 % 2);
    println!("-7 rem_euclid 2 = {:?}", (-7i32).rem_euclid(2));
    println!("-7 div_euclid 2 = {:?}", (-7i32).div_euclid(2));
    println!("u8 checked = {:?}", u8::MAX.checked_add(1));
    println!("u8 wrapping = {:?}", u8::MAX.wrapping_add(1));
    println!("u8 saturating = {:?}", u8::MAX.saturating_add(1));
    println!("u8 overflowing = {:?}", u8::MAX.overflowing_add(1));
    println!(
        "i8 operations = {:?}",
        (
            i8::MIN.checked_sub(1),
            i8::MIN.wrapping_sub(1),
            i8::MIN.saturating_sub(1),
            i8::MIN.overflowing_sub(1)
        )
    );
    println!(
        "i16 operations = {:?}",
        (
            i16::MAX.checked_mul(2),
            i16::MAX.wrapping_mul(2),
            i16::MAX.saturating_mul(2),
            i16::MAX.overflowing_mul(2)
        )
    );
    println!(
        "u16 operations = {:?}",
        (
            u16::MAX.checked_add(2),
            u16::MAX.wrapping_add(2),
            u16::MAX.saturating_add(2),
            u16::MAX.overflowing_add(2)
        )
    );
    println!(
        "i32 operations = {:?}",
        (
            i32::MAX.checked_add(1),
            i32::MAX.wrapping_add(1),
            i32::MAX.saturating_add(1),
            i32::MAX.overflowing_add(1)
        )
    );
    println!(
        "u32 operations = {:?}",
        (
            u32::MAX.checked_add(1),
            u32::MAX.wrapping_add(1),
            u32::MAX.saturating_add(1),
            u32::MAX.overflowing_add(1)
        )
    );
    println!(
        "i64 operations = {:?}",
        (
            i64::MAX.checked_add(1),
            i64::MAX.wrapping_add(1),
            i64::MAX.saturating_add(1),
            i64::MAX.overflowing_add(1)
        )
    );
    println!(
        "u64 operations = {:?}",
        (
            u64::MAX.checked_add(1),
            u64::MAX.wrapping_add(1),
            u64::MAX.saturating_add(1),
            u64::MAX.overflowing_add(1)
        )
    );
    println!(
        "i128 operations = {:?}",
        (
            i128::MAX.checked_add(1),
            i128::MAX.wrapping_add(1),
            i128::MAX.saturating_add(1),
            i128::MAX.overflowing_add(1)
        )
    );
    println!(
        "u128 operations = {:?}",
        (
            u128::MAX.checked_add(1),
            u128::MAX.wrapping_add(1),
            u128::MAX.saturating_add(1),
            u128::MAX.overflowing_add(1)
        )
    );
    println!(
        "usize operations = {:?}",
        (
            usize::MAX.checked_add(1),
            usize::MAX.wrapping_add(1),
            usize::MAX.saturating_add(1),
            usize::MAX.overflowing_add(1)
        )
    );
    println!(
        "isize operations = {:?}",
        (
            isize::MAX.checked_add(1),
            isize::MAX.wrapping_add(1),
            isize::MAX.saturating_add(1),
            isize::MAX.overflowing_add(1)
        )
    );
    println!("u32 max >> 1 = {:?}", u32::MAX >> 1);
    println!("-1i32 >> 1 = {:?}", -1i32 >> 1);
    println!("1u32 << 31 = {:?}", 1u32 << 31);
    println!("3.7 as i32 = {:?}", 3.7f64 as i32);
    println!("-3.7 as u8 = {:?}", -3.7f64 as u8);
    println!("300i32 as u8 = {:?}", 300i32 as u8);
    println!("-1i32 as u32 = {:?}", -1i32 as u32);
    println!("u32 max as i32 = {:?}", u32::MAX as i32);
    println!("NaN as i32 = {:?}", std::hint::black_box(f64::NAN) as i32);
    println!("1e20 as i32 = {:?}", 1e20f64 as i32);
    // SAFETY: each truncates to a value its integer holds.
    let unchecked: (i32, u8) =
        unsafe { ((-3.7f64).to_int_unchecked(), 250.9f32.to_int_unchecked()) };
    println!("to_int_unchecked = {unchecked:?}");
    println!("char as u32 = {:?}", 'a' as u32);
    println!("u8 as char = {:?}", 97u8 as char);
    println!("i64 as f64 = {:?}", i64::MAX as f64);
    println!("bool as i32 = {:?}", true as i32);
    println!("bit and = {:?}", 0b1100u8 & 0b1010u8);
    println!("bit or = {:?}", 0b1100u8 | 0b0011u8);
    println!("bit xor = {:?}", 0b1100u8 ^ 0b1010u8);
    println!("bit not = {:?}", !0b1111_0000u8);
    println!("count ones = {:?}", 0b1011u32.count_ones());
    println!("leading zeros = {:?}", 1u16.leading_zeros());
    println!("pow = {:?}", 3i32.pow(4));
    println!("abs = {:?}", (-9i32).abs());
    println!("signum = {:?}", (-9i32).signum());
    println!(
        "min max clamp = {:?}",
        (
            std::hint::black_box(3i32).min(7),
            std::hint::black_box(3i32).max(7),
            std::hint::black_box(12i32).clamp(0, 10)
        )
    );
    println!("f32 sum = {:?}", 0.1f32 + 0.2f32);
    println!("round positive = {:?}", 2.5f64.round());
    println!("round negative = {:?}", (-2.5f64).round());
    println!(
        "float methods = {:?}",
        (
            2.9f64.floor(),
            9.0f64.sqrt(),
            2.0f64.powi(10),
            9.0f64.powf(0.5)
        )
    );
    println!(
        "hypot degrees = {:?}",
        (3.0f64.hypot(4.0), std::f64::consts::PI.to_degrees())
    );
    for value in [
        1.0,
        0.1,
        1e21,
        1e-7,
        f64::MAX,
        f64::MIN_POSITIVE,
        -0.0,
        f64::NAN,
        f64::INFINITY,
    ] {
        println!("float display/debug = {} {:?}", value, value);
    }
    println!(
        "integer limits = {} {} {} {}",
        i64::MAX,
        u64::MAX,
        i128::MIN,
        usize::MAX
    );
    println!("cmp max = {:?}", std::cmp::max(1i64, 2));
    println!(
        "i64 sum = {:?}",
        std::hint::black_box(vec![1i64, 2, 3, 4])
            .iter()
            .sum::<i64>()
    );
    println!("parse i8 = {:?}", "-8".parse::<i8>());
    println!("parse i16 = {:?}", "-16".parse::<i16>());
    println!("parse i32 = {:?}", "-32".parse::<i32>());
    println!("parse i64 = {:?}", "-64".parse::<i64>());
    println!("parse i128 = {:?}", "-128".parse::<i128>());
    println!("parse isize = {:?}", "-99".parse::<isize>());
    println!("parse u8 = {:?}", "8".parse::<u8>());
    println!("parse u16 = {:?}", "16".parse::<u16>());
    println!("parse u32 = {:?}", "32".parse::<u32>());
    println!("parse u64 = {:?}", "64".parse::<u64>());
    println!("parse u128 = {:?}", "128".parse::<u128>());
    println!("parse usize = {:?}", "99".parse::<usize>());
    println!("parse f32 = {:?}", "1.25".parse::<f32>());
    println!("parse f64 = {:?}", "-2.5".parse::<f64>());
}
