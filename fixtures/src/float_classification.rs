use std::num::FpCategory;

fn category(value: f64) -> &'static str {
    match value.classify() {
        FpCategory::Nan => "nan",
        FpCategory::Infinite => "infinite",
        FpCategory::Zero => "zero",
        FpCategory::Subnormal => "subnormal",
        FpCategory::Normal => "normal",
    }
}

pub fn main() {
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
