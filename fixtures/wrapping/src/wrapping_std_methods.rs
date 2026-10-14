//! What the standard library computes with the operators wraps too: powers, absolute values,
//! sums and products. The `checked_` and `overflowing_` methods say so whatever the setting.

fn values() -> Vec<i32> {
    vec![i32::MAX, i32::MAX, 3]
}

pub fn main() {
    println!("{} {}", 3_i32.pow(21), 2_u8.pow(9));
    println!("{} {}", i32::MIN.abs(), i64::MIN.abs());
    println!("{}", values().iter().sum::<i32>());
    println!("{}", values().iter().product::<i32>());
    println!("{}", (1_u8..=200).map(u32::from).sum::<u32>());
    println!("{}", (250_u8..=255).sum::<u8>());
    println!("{:?} {:?}", 3_i32.checked_pow(21), i32::MIN.checked_abs());
    println!("{:?}", i32::MAX.overflowing_add(1));
    println!("{}", (-7_i32).rem_euclid(3));
    println!("{}", i32::MIN.wrapping_div(-1));
}
