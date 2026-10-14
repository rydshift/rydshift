//! A float printed with a precision rounds the exact binary value it holds, half to even only
//! where that value is exactly halfway: `2.675` holds a little less than it reads, `0.125` holds
//! exactly what it reads.

pub fn main() {
    let values: Vec<f64> = vec![
        0.125,
        0.375,
        2.5,
        3.5,
        2.675,
        1.005,
        0.045,
        1e-7,
        123_456.785,
        0.5,
    ];
    for value in &values {
        println!(
            "{value} {value:.0} {value:.1} {value:.2} {value:.3} {value:e} {value:.2e} {value:.0e}"
        );
    }
    let singles: Vec<f32> = vec![0.125, 2.675, 0.3, 16_777_215.5, 1.5];
    for value in &singles {
        println!("{value} {value:.0} {value:.1} {value:.2} {value:.7} {value:e} {value:.1e}");
    }
    println!("{:.30} {:.20}", 0.1_f64, 0.1_f32);
    println!(
        "{:+.2} {:08.3} {:<10.1}| {:^12.4e}|",
        -0.005_f64, 6.02214_f64, 2.25_f64, 1234.5_f64
    );
    println!("{:.1} {:.0} {:.3}", -0.05_f64, -0.5_f64, f64::NAN);
    println!("{:.2} {:e}", f64::INFINITY, f64::NEG_INFINITY);
    println!("{:.1} {:.0}", f64::MAX, f64::MIN_POSITIVE);
}
