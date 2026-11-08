//! Covers: fixtures::float_bits, fixtures::float_classification, fixtures::float_parsing,
//! fixtures::float_parts, fixtures::float_precision_ties, fixtures::float_single_precision.
//! Floats as Rust holds them: bits, signed zeros, subnormals, NaN payloads and the total order;
//! classification; text parsed rounding once; the pieces `flt2dec` hands a writer; precision
//! rounding the exact binary value, half to even only at an exact tie; and `f32` rounded after
//! every operation.

use std::fmt::{self, Write};
use std::num::FpCategory;

fn bits() {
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

fn category(value: f64) -> &'static str {
    match value.classify() {
        FpCategory::Nan => "nan",
        FpCategory::Infinite => "infinite",
        FpCategory::Zero => "zero",
        FpCategory::Subnormal => "subnormal",
        FpCategory::Normal => "normal",
    }
}

fn classification() {
    println!("{}", category(f64::NAN));
    println!("{}", category(f64::NEG_INFINITY));
    println!("{}", category(-0.0));
    println!("{}", category(f64::from_bits(1)));
    println!("{}", category(1.0));
    println!(
        "{}",
        matches!(f32::from_bits(1).classify(), FpCategory::Subnormal)
    );
}

fn parsing() {
    // Just past the halfway point between 1 and the next `f32`.
    let past_tie = "1.000000059604644775390625001";
    println!("{past_tie} as f32 = {:?}", past_tie.parse::<f32>());
    println!("{past_tie} as f64 = {:?}", past_tie.parse::<f64>());
    let tie = "1.000000059604644775390625";
    println!("{tie} as f32 = {:?}", tie.parse::<f32>());
    for text in [
        "3.4028236e38",
        "3.4028235e38",
        "1e-46",
        "1.4e-45",
        "-0",
        "inf",
        "-NaN",
        "1_0",
        " 1",
        "+.5",
        "5.",
    ] {
        println!("{text:?} as f32 = {:?}", text.parse::<f32>());
    }
}

#[derive(Default)]
struct Calls {
    seen: Vec<String>,
}

impl Write for Calls {
    fn write_str(&mut self, piece: &str) -> fmt::Result {
        self.seen.push(format!("s{piece:?}"));
        Ok(())
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        self.seen.push(format!("c{character:?}"));
        Ok(())
    }
}

/// The calls writing `arguments` makes, joined.
fn calls(arguments: fmt::Arguments<'_>) -> String {
    let mut sink = Calls::default();
    let written = sink.write_fmt(arguments);
    format!("{written:?} {}", sink.seen.join(" "))
}

#[expect(
    clippy::unreadable_literal,
    reason = "the fixture writes floats whose digits it means to show"
)]
fn parts() {
    let small = 0.000123_f64;
    let whole = 100.0_f64;
    let mixed = 12.375_f64;
    let negative = -2.5_f64;
    let zero = 0.0_f64;
    let negative_zero = -0.0_f64;
    let big = 1e300_f64;
    let tiny = 5e-324_f64;
    let single = 0.1_f32;
    let power = 1024.0_f64;
    println!("{}", calls(format_args!("{whole}")));
    println!("{}", calls(format_args!("{whole:?}")));
    println!("{}", calls(format_args!("{small}")));
    println!("{}", calls(format_args!("{small:?}")));
    println!("{}", calls(format_args!("{mixed}")));
    println!("{}", calls(format_args!("{mixed:.1}")));
    println!("{}", calls(format_args!("{mixed:.6}")));
    println!("{}", calls(format_args!("{whole:.0}")));
    println!("{}", calls(format_args!("{small:.2}")));
    println!("{}", calls(format_args!("{negative:>8}")));
    println!("{}", calls(format_args!("{negative:<8.2}")));
    println!("{}", calls(format_args!("{negative:^9}")));
    println!("{}", calls(format_args!("{negative:08.3}")));
    println!("{}", calls(format_args!("{mixed:+010}")));
    println!("{}", calls(format_args!("{mixed:010}")));
    println!("{}", calls(format_args!("{mixed:*>12?}")));
    println!("{}", calls(format_args!("{zero}")));
    println!("{}", calls(format_args!("{zero:?}")));
    println!("{}", calls(format_args!("{zero:.3}")));
    println!("{}", calls(format_args!("{negative_zero:+}")));
    println!("{}", calls(format_args!("{negative_zero:05}")));
    println!("{}", calls(format_args!("{:.70}", 0.5_f64)));
    println!("{}", calls(format_args!("{big:.0}")));
    println!("{}", calls(format_args!("{big}")));
    println!("{}", calls(format_args!("{big:?}")));
    println!("{}", calls(format_args!("{tiny:?}")));
    println!("{}", calls(format_args!("{tiny:.3}")));
    println!("{}", calls(format_args!("{power:.2}")));
    println!("{}", calls(format_args!("{single}")));
    println!("{}", calls(format_args!("{single:.12}")));
    println!("{}", calls(format_args!("{mixed:e}")));
    println!("{}", calls(format_args!("{mixed:E}")));
    println!("{}", calls(format_args!("{whole:e}")));
    println!("{}", calls(format_args!("{small:e}")));
    println!("{}", calls(format_args!("{mixed:.6e}")));
    println!("{}", calls(format_args!("{whole:.0e}")));
    println!("{}", calls(format_args!("{zero:e}")));
    println!("{}", calls(format_args!("{zero:.2e}")));
    println!("{}", calls(format_args!("{zero:.0E}")));
    println!("{}", calls(format_args!("{negative:+012.2e}")));
    println!("{}", calls(format_args!("{}", f64::NAN)));
    println!("{}", calls(format_args!("{:+08}", f64::NAN)));
    println!("{}", calls(format_args!("{:+}", f64::INFINITY)));
    println!("{}", calls(format_args!("{:08}", f64::NEG_INFINITY)));
    println!("{}", calls(format_args!("{:>6e}", f64::INFINITY)));
    println!("{}", calls(format_args!("{:.5e}", 1200_u32)));
    println!("{}", calls(format_args!("{:e}", 1200_u32)));
    println!("{}", calls(format_args!("{:+012.4e}", -36_i64)));
    println!("{}", calls(format_args!("{:.1e}", 1250_u16)));
}

fn ties() {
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

fn single_values() -> Vec<f32> {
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

fn single() {
    let numbers = single_values();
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

pub fn main() {
    bits();
    classification();
    parsing();
    parts();
    ties();
    single();
}
