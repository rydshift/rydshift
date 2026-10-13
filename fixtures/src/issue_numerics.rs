fn signed_division() {
    println!(
        "i8 div rem = {:?}",
        (-7i8 / 2, -7i8 % 2, 7i8 / -2, 7i8 % -2)
    );
    println!(
        "i16 div rem = {:?}",
        (-7i16 / 2, -7i16 % 2, 7i16 / -2, 7i16 % -2)
    );
    println!(
        "i32 div rem = {:?}",
        (-7i32 / 2, -7i32 % 2, 7i32 / -2, 7i32 % -2)
    );
    println!(
        "i64 div rem = {:?}",
        (-7i64 / 2, -7i64 % 2, 7i64 / -2, 7i64 % -2)
    );
    println!(
        "i128 div rem = {:?}",
        (-7i128 / 2, -7i128 % 2, 7i128 / -2, 7i128 % -2)
    );
    println!(
        "isize div rem = {:?}",
        (-7isize / 2, -7isize % 2, 7isize / -2, 7isize % -2)
    );
}

fn shifts() {
    println!(
        "unsigned shifts = {:?}",
        (
            u8::MAX >> 1,
            u16::MAX >> 1,
            u32::MAX >> 1,
            u64::MAX >> 1,
            u128::MAX >> 1,
            usize::MAX >> 33,
        )
    );
}

fn casts() {
    println!(
        "i8 casts = {:?}",
        (
            -1i8 as u8,
            -1i8 as u16,
            -1i8 as u32,
            -1i8 as u64,
            -1i8 as u128,
            -1i8 as usize
        )
    );
    println!(
        "u8 casts = {:?}",
        (
            255u8 as i8,
            255u8 as i16,
            255u8 as i32,
            255u8 as i64,
            255u8 as i128,
            255u8 as isize
        )
    );
    println!(
        "i16 casts = {:?}",
        (
            300i16 as i8,
            -1i16 as u8,
            -1i16 as u16,
            -1i16 as u32,
            -1i16 as u64,
            -1i16 as u128,
            -1i16 as usize
        )
    );
    println!(
        "u16 casts = {:?}",
        (
            65_535u16 as u8,
            65_535u16 as i8,
            65_535u16 as i16,
            65_535u16 as isize
        )
    );
    println!(
        "i32 casts = {:?}",
        (
            70_000i32 as i8,
            70_000i32 as u8,
            70_000i32 as u16,
            70_000i32 as i16,
            -1i32 as u32,
            -1i32 as u64,
            -1i32 as u128,
            -1i32 as usize
        )
    );
    println!(
        "u32 casts = {:?}",
        (
            u32::MAX as u8,
            u32::MAX as u16,
            u32::MAX as i8,
            u32::MAX as i16,
            u32::MAX as i32,
            u32::MAX as isize
        )
    );
    println!(
        "i64 casts = {:?}",
        (
            4_294_967_297i64 as i8,
            4_294_967_297i64 as u8,
            4_294_967_297i64 as i16,
            4_294_967_297i64 as u16,
            4_294_967_297i64 as i32,
            4_294_967_297i64 as u32,
            -1i64 as u64,
            -1i64 as u128,
            -1i64 as usize
        )
    );
    println!(
        "u64 casts = {:?}",
        (
            u64::MAX as u8,
            u64::MAX as u16,
            u64::MAX as u32,
            u64::MAX as i8,
            u64::MAX as i16,
            u64::MAX as i32,
            u64::MAX as i64,
            u64::MAX as isize
        )
    );
    println!(
        "i128 casts = {:?}",
        (
            i128::MAX as i8,
            i128::MAX as u8,
            i128::MAX as i16,
            i128::MAX as u16,
            i128::MAX as i32,
            i128::MAX as u32,
            i128::MAX as i64,
            i128::MAX as u64,
            i128::MAX as isize,
            -1i128 as u128,
            -1i128 as usize
        )
    );
    println!(
        "u128 casts = {:?}",
        (
            u128::MAX as u8,
            u128::MAX as u16,
            u128::MAX as u32,
            u128::MAX as u64,
            u128::MAX as i8,
            u128::MAX as i16,
            u128::MAX as i32,
            u128::MAX as i64,
            u128::MAX as i128,
            u128::MAX as isize
        )
    );
    println!(
        "isize casts = {:?}",
        (
            -1isize as i8,
            -1isize as i16,
            -1isize as i32,
            -1isize as u8,
            -1isize as u16,
            -1isize as u32,
            -1isize as u64,
            -1isize as u128,
            -1isize as usize
        )
    );
    println!(
        "usize casts = {:?}",
        (
            usize::MAX as u8,
            usize::MAX as u16,
            usize::MAX as u32,
            usize::MAX as u64,
            usize::MAX as u128,
            usize::MAX as i8,
            usize::MAX as i16,
            usize::MAX as i32,
            usize::MAX as i64,
            usize::MAX as i128,
            usize::MAX as isize
        )
    );
    println!(
        "float char casts = {:?}",
        (
            3.7f64 as i32,
            -3.7f64 as u8,
            300i32 as u8,
            'a' as u32,
            97u8 as char
        )
    );
}

pub fn panic_case_i32_add_overflow() {
    println!("{}", std::hint::black_box(i32::MAX) + 1);
}

pub fn panic_case_i32_mul_overflow() {
    println!("{}", std::hint::black_box(i32::MAX) * 2);
}

pub fn panic_case_i32_sub_overflow() {
    println!("{}", std::hint::black_box(i32::MIN) - 1);
}

pub fn panic_case_u8_add_overflow() {
    println!("{}", std::hint::black_box(u8::MAX) + 1);
}

pub fn panic_case_u8_mul_overflow() {
    println!("{}", std::hint::black_box(200u8) * 2);
}

pub fn panic_case_u8_sub_overflow() {
    println!("{}", std::hint::black_box(0u8) - 1);
}

pub fn panic_case_division_by_zero() {
    println!("{}", 1i32 / std::hint::black_box(0));
}

pub fn panic_case_u8_division_by_zero() {
    println!("{}", 1u8 / std::hint::black_box(0));
}

pub fn panic_case_min_div_negative_one() {
    println!("{}", std::hint::black_box(i32::MIN) / -1);
}

pub fn main() {
    println!("integer division = {:?}", 7i32 / 2);
    println!("wrapping add = {:?}", 10u8.wrapping_add(250));
    println!("bitwise not = {:?}", !5i32);
    signed_division();
    shifts();
    casts();
    println!("f32 arithmetic = {:?}", (0.1f32 + 0.2f32) * 10.0f32);
    println!(
        "wide sums = {:?}",
        (
            [1i64, 2, 3].into_iter().sum::<i64>(),
            [1u64, 2, 3].into_iter().sum::<u64>(),
            [1i128, 2, 3].into_iter().sum::<i128>(),
        )
    );
    println!(
        "wide max = {:?}",
        (
            std::cmp::max(1i64, 2),
            std::cmp::max(1u64, 2),
            std::cmp::max(1i128, 2),
        )
    );
    println!("limits = {:?} {:?}", usize::MAX, i64::MAX);
}
