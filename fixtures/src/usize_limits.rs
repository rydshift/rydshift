//! `usize` is 64 bits where the crate is analysed. Up to 2^53 every value is exact, and its
//! overflow is at the type's own maximum: a value between the two stops the generated program,
//! which the runtime's own tests show.

pub fn main() {
    let below: usize = 9_007_199_254_740_990;
    println!(
        "{below} {:?} {:?}",
        below.checked_add(1),
        below.checked_sub(below + 1)
    );
    println!(
        "{:?} {:?}",
        usize::MAX.checked_add(1),
        usize::MAX.checked_mul(2)
    );
    println!("{}", usize::MAX);
    println!("{}", usize::MAX.wrapping_add(2));
    println!("{}", 0_usize.wrapping_sub(1) == usize::MAX);
    println!("{:?}", usize::MAX.overflowing_add(1));
    println!("{}", usize::MAX.saturating_add(5) == usize::MAX);
    let shifted: usize = 1 << 52;
    println!("{shifted} {}", shifted.count_ones());
    let length = vec![0_u8; 3].len();
    println!("{}", length * (1 << 50));
}
