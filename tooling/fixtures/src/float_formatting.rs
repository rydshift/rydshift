pub fn main() {
    let values: [f64; 14] = [
        0.0,
        -0.0,
        1.0,
        0.1 + 0.2,
        1e15,
        1e16,
        1e21,
        1.5e300,
        1e-5,
        1e-7,
        1.234e-10,
        f64::MAX,
        f64::MIN_POSITIVE,
        123_456_789.123_456_79,
    ];
    for value in values {
        println!("{value} | {value:?} | {value:e} | {value:.3} | {value:10.2}|");
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        println!("{value} | {value:?} | {value:.2} | {value:>8}|");
    }
    let singles: [f32; 6] = [0.1, 1e10, 1e-8, 16777217.0, f32::MAX, 3.4028235e38];
    for value in singles {
        println!("{value} | {value:?} | {value:e}");
    }
    println!("{} {} {}", 1.0e7_f64, 12345678.0_f64, 0.000001_f64);
    println!("{:?} {:?} {:?}", 1.0e7_f64, 1.0e16_f64, 0.00001_f64);
    println!(
        "{:+} {:+.1} {:08.3} {:+08.2}",
        2.5_f64, -0.04_f64, -3.24159_f64, 7.0_f64
    );
    println!("{}", 255.0_f64 as u8 as f32 / 3.0);
    println!(
        "{:?}",
        (
            1.0_f64 / 3.0,
            2.0_f32 / 3.0,
            1e100_f64.sqrt(),
            (-1.0_f64).sqrt().is_nan()
        )
    );
    println!(
        "{} {} {}",
        9007199254740993_i64 as f64,
        u64::MAX as f64,
        i128::MAX as f32
    );
    println!(
        "{} {} {}",
        2.5_f64.round(),
        -2.5_f64.round(),
        0.5_f64.round()
    );
    println!(
        "{} {} {}",
        7.9_f64.trunc(),
        -7.9_f64.floor(),
        7.1_f64.ceil()
    );
    println!("{:?} {:?}", "1e3".parse::<f64>(), ".5".parse::<f64>());
    println!(
        "{:?} {:?} {:?}",
        "inf".parse::<f64>(),
        "NaN".parse::<f64>().map(f64::is_nan),
        "1_0".parse::<f64>().is_err()
    );
}
