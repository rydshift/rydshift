//! A float's bits, read and written as Rust does: the sign of zero, subnormals and the
//! payload of a NaN included, and the total order over all of them.

pub fn main() {
    println!("{:#x} {:#x}", (-0.0_f64).to_bits(), 0.0_f32.to_bits());
    println!("{:?}", f64::from_bits(1));
    println!("{:?}", f32::from_bits(0x0000_0001));
    println!("{:#x}", f32::MIN_POSITIVE.to_bits());
    let quiet = f64::from_bits(0x7FF8_0000_0000_0001);
    println!("{} {:#x}", quiet.is_nan(), quiet.to_bits());
    let mut values = vec![1.0_f64, -0.0, 0.0, f64::INFINITY, -1.5, f64::NEG_INFINITY];
    values.sort_by(f64::total_cmp);
    println!("{values:?}");
    println!("{:?}", (-0.0_f64).total_cmp(&0.0));
    println!("{} {}", 1.0_f64.next_up() > 1.0, (-0.0_f32).next_up());
    println!("{} {}", f64::EPSILON, f32::EPSILON);
}
