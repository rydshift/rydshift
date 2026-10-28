//! `f32 = "f64"`, set for the module by its table: an `f32`'s arithmetic and casts are not
//! rounded, so it holds the `f64` a number computes. What is computed here is exact in either
//! width; the item that sets `exact` back rounds after each addition, as Rust does, which a
//! sum that drifts shows.

/// A short computation, exact in an `f32` and in an `f64` alike.
fn scaled(value: f32) -> f32 {
    value * 2.5 - 1.25
}

/// Ten additions of a tenth, which drift from one only when each is rounded to an `f32`.
#[cfg_attr(rydshift, rydshift_tool::translate(f32 = "exact"))]
fn drifted() -> f32 {
    let mut total = 0.0_f32;
    for _ in 0..10 {
        total += 0.1;
    }
    total
}

pub fn main() {
    println!("{}", scaled(3.0));
    println!("{}", 0.5_f32 + 0.25_f32);
    println!("{}", 16_777_216_i32 as f32 * 0.5);
    println!("{}", drifted());
}
