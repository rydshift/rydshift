pub fn main() {
    let a: i32 = -17;
    let b: i32 = 5;
    println!(
        "{:?} {:?} {:?}",
        a.checked_abs(),
        i32::MIN.checked_abs(),
        a.wrapping_abs()
    );
    println!(
        "{:?} {:?}",
        i32::MIN.overflowing_abs(),
        i32::MIN.saturating_abs()
    );
    println!(
        "{:?} {:?} {:?}",
        a.checked_div(b),
        a.checked_div(0),
        a.checked_rem(b)
    );
    println!("{:?} {:?}", a.checked_neg(), i32::MIN.checked_neg());
    println!(
        "{:?} {:?} {:?}",
        1i32.checked_shl(4),
        1i32.checked_shl(40),
        a.checked_shr(2)
    );
    println!("{:?} {:?}", 3i32.checked_pow(4), 3i32.checked_pow(40));
    println!(
        "{} {} {}",
        a.wrapping_div(b),
        a.wrapping_rem(b),
        i32::MIN.wrapping_neg()
    );
    println!(
        "{} {} {}",
        1i32.wrapping_shl(33),
        a.wrapping_shr(33),
        3i32.wrapping_pow(40)
    );
    println!(
        "{} {} {}",
        i32::MIN.saturating_div(-1),
        a.saturating_neg(),
        3i32.saturating_pow(40)
    );
    println!(
        "{:?} {:?} {:?}",
        i32::MIN.overflowing_div(-1),
        a.overflowing_rem(b),
        a.overflowing_neg()
    );
    println!(
        "{:?} {:?} {:?}",
        1i32.overflowing_shl(33),
        a.overflowing_shr(33),
        3i32.overflowing_pow(40)
    );
    let bits: u32 = 0b1011_0000;
    println!(
        "{} {} {} {}",
        bits.count_zeros(),
        bits.leading_ones(),
        bits.trailing_ones(),
        bits.trailing_zeros()
    );
    println!(
        "{} {} {} {}",
        bits.rotate_left(3),
        bits.rotate_right(3),
        bits.swap_bytes(),
        bits.reverse_bits()
    );
    println!("{} {} {}", a.is_positive(), a.is_negative(), a.abs_diff(b));
    println!(
        "{} {:?} {} {} {}",
        50u32.isqrt(),
        50i32.checked_isqrt(),
        100u32.ilog(3),
        100u32.ilog2(),
        100u32.ilog10()
    );
    println!(
        "{:?} {:?} {:?}",
        0u32.checked_ilog(3),
        0u32.checked_ilog2(),
        0u32.checked_ilog10()
    );
    println!(
        "{:?} {:?}",
        i32::from_str_radix("-ff", 16),
        u8::from_str_radix("zz", 36)
    );
    println!(
        "{:?} {:?} {:?}",
        0x1234_5678u32.to_le_bytes(),
        0x1234_5678u32.to_be_bytes(),
        258u16.to_ne_bytes()
    );
    println!(
        "{} {} {}",
        u32::from_le_bytes([1, 2, 3, 4]),
        u32::from_be_bytes([1, 2, 3, 4]),
        u16::from_ne_bytes([2, 1])
    );
    println!(
        "{} {} {:?} {}",
        64u32.is_power_of_two(),
        65u32.next_power_of_two(),
        u32::MAX.checked_next_power_of_two(),
        5u64.pow(3)
    );
    println!(
        "{} {} {} {} {}",
        12u32.is_multiple_of(4),
        7usize.is_multiple_of(2),
        12u8.is_multiple_of(0),
        0u64.is_multiple_of(0),
        u128::MAX.is_multiple_of(5)
    );
    let x: f64 = 2.5;
    let y: f64 = -0.75;
    println!(
        "{} {} {} {}",
        x.round_ties_even(),
        y.fract(),
        x.cbrt(),
        x.exp()
    );
    println!("{} {} {} {}", x.exp2(), y.exp_m1(), x.ln(), x.ln_1p());
    println!("{} {}", x.log2(), x.log10());
    println!("{} {}", x.sin(), x.cos());
    println!("{} {} {} {}", y.asin(), y.acos(), y.atan(), y.atan2(x));
    println!("{:?} {} {} {}", x.sin_cos(), x.sinh(), x.cosh(), x.tanh());
    println!("{} {} {}", x.asinh(), x.acosh(), y.atanh());
    println!(
        "{} {} {}",
        x.copysign(y),
        x.mul_add(y, 1.0),
        x.clamp(0.0, 1.0)
    );
    #[expect(
        deprecated,
        reason = "the fixture holds `abs_sub`, which Rust deprecates for how it treats a NaN"
    )]
    let differences = (
        x.abs_sub(y),
        y.abs_sub(x),
        f64::NAN.abs_sub(1.0),
        2.5_f32.abs_sub(0.75),
        0.75_f32.abs_sub(f32::NAN),
    );
    println!("{differences:?}");
    println!("{} {} {} {}", x.min(y), x.max(y), x.to_radians(), x.recip());
    println!(
        "{} {} {} {}",
        x.is_infinite(),
        x.is_finite(),
        x.is_normal(),
        f64::MIN_POSITIVE.is_subnormal()
    );
    println!(
        "{} {} {:?}",
        y.is_sign_positive(),
        y.is_sign_negative(),
        x.total_cmp(&y)
    );
    println!(
        "{} {} {}",
        x.to_bits(),
        f64::from_bits(4612811918334230528),
        1.5f32.to_bits()
    );
    println!("{} {} {}", x.abs(), y.signum(), x.powi(3));
    let byte: u8 = b'q';
    println!(
        "{} {} {} {}",
        byte.is_ascii_lowercase(),
        byte.is_ascii_digit(),
        byte.to_ascii_uppercase(),
        byte.eq_ignore_ascii_case(&b'Q')
    );
    println!(
        "{} {} {}",
        byte.is_ascii_punctuation(),
        byte.is_ascii_hexdigit(),
        byte.is_ascii_whitespace()
    );
    let converted: Result<u8, _> = 300i32.try_into();
    let fits: Result<u8, _> = 200i32.try_into();
    println!("{:?} {:?}", converted.is_err(), fits);
    println!("{:?} {:?}", true.then(|| a.pow(2)), false.then_some(4));
    let order = 3.cmp(&4);
    println!(
        "{} {} {} {}",
        order.is_ne(),
        order.is_le(),
        order.reverse().is_gt(),
        order.is_eq()
    );
    println!(
        "{} {}",
        std::cmp::max_by(3, 9, |left: &i32, right: &i32| left.cmp(right)),
        std::cmp::min_by_key(-3, 2, |value: &i32| value.abs())
    );
    let rounded: Vec<f64> = [1.4, 2.6].iter().copied().map(f64::ceil).collect();
    let magnitudes: Vec<i32> = [-1, 2].iter().copied().map(i32::abs).collect();
    println!("{:?} {:?}", rounded, magnitudes);
}
