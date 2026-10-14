//! An `f32` is rounded to single precision after every operation, not once at the end: sums,
//! products, quotients, square roots and fused multiply-adds, its methods and the way it prints,
//! at the edges of its range and among its subnormals.

fn values() -> Vec<f32> {
    vec![
        0.1,
        0.2,
        1.0 / 3.0,
        16_777_216.0,
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::EPSILON,
        1.0e-45,
        -0.0,
        f32::INFINITY,
    ]
}

pub fn main() {
    let numbers = values();
    let (tenth, fifth, third, big) = (numbers[0], numbers[1], numbers[2], numbers[3]);
    println!("{} {} {}", tenth + fifth, tenth * 3.0, third * 3.0);
    println!("{} {} {}", big + 1.0, big + 2.0, (big + 1.0) - big);
    let mut total = 0.0_f32;
    for _ in 0..10 {
        total += tenth;
    }
    println!("{total} {:?} {}", total, total == 1.0);
    println!(
        "{} {} {}",
        numbers[4] * 2.0,
        numbers[4] + numbers[4] / 2.0,
        -numbers[4] * 2.0
    );
    println!(
        "{:?} {:?} {:?}",
        numbers[5] / 2.0,
        numbers[7],
        numbers[7] / 2.0
    );
    println!("{} {}", 1.0 + numbers[6], 1.0 + numbers[6] / 2.0);
    println!("{:?} {:?}", 2.0_f32.sqrt(), tenth.sqrt());
    println!(
        "{:?} {:?}",
        tenth.mul_add(3.0, fifth),
        (tenth * 3.0) + fifth
    );
    println!(
        "{:?} {:?} {:?}",
        third.powi(3),
        third.powf(0.5),
        third.recip()
    );
    println!("{:?} {:?}", (tenth as f64), f64::from(tenth));
    println!("{:?} {:?}", 0.1_f64 as f32, 1e40_f64 as f32);
    println!("{:?} {:?}", (16_777_217_u32 as f32), (u64::MAX as f32));
    println!("{:e} {:.10} {:.3e}", third, third, numbers[4]);
    println!(
        "{:?} {:?} {:?}",
        numbers[8],
        numbers[9] - numbers[4],
        1.0 / numbers[8]
    );
    println!("{:?} {:?}", third.max(f32::NAN), third.clamp(0.4, 0.5));
    println!(
        "{} {} {}",
        third.to_bits(),
        (tenth + fifth).to_bits(),
        f32::from_bits(0x3EAA_AAAB)
    );
    println!(
        "{:?} {:?} {:?}",
        third.round(),
        (2.5_f32).round(),
        (2.5_f32).round_ties_even()
    );
    println!("{:?} {:?}", third.fract(), (-1.5_f32).trunc());
    println!(
        "{:?} {:?}",
        (16_777_216.0_f32 + 1.0) as u32,
        (-1.5_f32) as u8
    );
}
