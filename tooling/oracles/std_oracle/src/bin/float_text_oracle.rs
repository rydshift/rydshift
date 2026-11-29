//! Rust's text of floats, run natively for the Swift runtime to replay (`FloatText` in
//! `mirror/swift`): one line per float, its width, its bits in hex and what each placeholder of
//! `float_text.rs` writes of it. The bit patterns are those `text.ts` checks the TypeScript
//! runtime over: the edges of every exponent and of the mantissa, then some from a fixed seed,
//! each with either sign.

#[path = "../oracle/float_text.rs"]
mod float_text;

use std::collections::BTreeSet;
use std::io::{self, BufWriter, Write};

/// `count` bit patterns of a float of `bits` bits with a mantissa of `mantissa` bits, each
/// with its sign clear and set.
fn patterns(bits: u32, mantissa: u32, count: usize) -> Vec<u64> {
    let exponents = bits.saturating_sub(mantissa).saturating_sub(1);
    let mantissa_mask = (1_u64 << mantissa).wrapping_sub(1);
    let mut values = BTreeSet::new();
    let mut ordered = Vec::new();
    let mut add = |value: u64, ordered: &mut Vec<u64>| {
        if values.insert(value) {
            ordered.push(value);
        }
    };
    for exponent in 0..(1_u64 << exponents) {
        for low in [
            0,
            1,
            2,
            mantissa_mask,
            mantissa_mask.wrapping_sub(1),
            1 << (mantissa - 1),
        ] {
            add((exponent << mantissa) | low, &mut ordered);
        }
    }
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let unsigned = (1_u64 << (bits - 1)).wrapping_sub(1);
    while ordered.len() < count {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        add((seed >> 3) & unsigned, &mut ordered);
    }
    let sign = 1_u64 << (bits - 1);
    let signed: Vec<u64> = ordered.iter().map(|value| value | sign).collect();
    ordered.extend(signed);
    ordered
}

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for bits in patterns(32, 23, 60_000) {
        let Ok(narrow) = u32::try_from(bits) else {
            continue;
        };
        writeln!(
            out,
            "f32 {bits:x} {}",
            float_text::f32_text(f32::from_bits(narrow))
        )?;
    }
    for bits in patterns(64, 52, 60_000) {
        writeln!(
            out,
            "f64 {bits:x} {}",
            float_text::f64_text(f64::from_bits(bits))
        )?;
    }
    out.flush()
}
