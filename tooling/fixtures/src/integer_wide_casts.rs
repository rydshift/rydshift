//! A wide integer cast to a float rounds once, to the float's own precision: never through a
//! wider float first, where a value just past a tie of the narrow float would land on the tie.

fn to_f32() {
    // Just past the halfway point between two `f32`s: an `f64` loses the last bit and lands
    // on the tie, which then rounds to even.
    let past_tie: u64 = (1 << 60) + (1 << 36) + 1;
    println!("u64 {past_tie} as f32 = {}", past_tie as f32);
    let negative: i64 = -((1 << 60) + (1 << 36) + 1);
    println!("i64 {negative} as f32 = {}", negative as f32);
    let wide: u128 = (1 << 100) + (1 << 76) + 1;
    println!("u128 {wide} as f32 = {}", wide as f32);
    let wide_negative: i128 = -((1 << 100) + (1 << 76) + 1);
    println!("i128 {wide_negative} as f32 = {}", wide_negative as f32);
    println!("u64::MAX as f32 = {}", u64::MAX as f32);
    println!("i64::MIN as f32 = {}", i64::MIN as f32);
    println!("u128::MAX as f32 = {}", u128::MAX as f32);
    println!("2^24 + 1 as f32 = {}", 16_777_217_u32 as f32);
}

fn to_f64() {
    let past_tie: u128 = (1 << 100) + (1 << 47) + 1;
    println!("u128 {past_tie} as f64 = {}", past_tie as f64);
    println!("u64::MAX as f64 = {}", u64::MAX as f64);
    println!("2^53 + 1 as f64 = {}", 9_007_199_254_740_993_u64 as f64);
    println!("i128::MIN as f64 = {}", i128::MIN as f64);
}

/// A float cast to `i32`, whatever it is.
fn to_i32(value: f64) -> i32 {
    value as i32
}

fn from_floats() {
    println!("f32 1e20 as u64 = {}", 1e20_f32 as u64);
    println!("f64 -1.5 as u64 = {}", -1.5_f64 as u64);
    println!("f64 NaN as i32 = {}", to_i32(f64::NAN));
    println!("f64 1e40 as u128 = {}", 1e40_f64 as u128);
    println!("f32 inf as i128 = {}", f32::INFINITY as i128);
}

pub fn main() {
    to_f32();
    to_f64();
    from_floats();
}
