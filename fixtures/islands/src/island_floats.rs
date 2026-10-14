//! Island functions that take and give floats. A float is a number on both sides; what is
//! checked is that each bit of it arrives, and that an `f32` stays one.

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

fn bits_of(value: f64) -> u64 {
    let pointer = (&raw const value).cast::<u64>();
    // SAFETY: an `f64` is eight bytes, and any eight bytes are a `u64`.
    unsafe { pointer.read_unaligned() }
}

fn from_bits(bits: u64) -> f64 {
    let pointer = (&raw const bits).cast::<f64>();
    // SAFETY: a `u64` is eight bytes, and any eight bytes are an `f64`.
    unsafe { pointer.read_unaligned() }
}

fn single_bits_of(value: f32) -> u32 {
    let pointer = (&raw const value).cast::<u32>();
    // SAFETY: an `f32` is four bytes, and any four bytes are a `u32`.
    unsafe { pointer.read_unaligned() }
}

fn single_from_bits(bits: u32) -> f32 {
    let pointer = (&raw const bits).cast::<f32>();
    // SAFETY: a `u32` is four bytes, and any four bytes are an `f32`.
    unsafe { pointer.read_unaligned() }
}

fn halve(value: f64) -> f64 {
    through_memory!(value) / 2.0
}

fn add_singles(left: f32, right: f32) -> f32 {
    through_memory!(left) + right
}

fn multiply_singles(left: f32, right: f32) -> f32 {
    through_memory!(left) * right
}

fn narrow(value: f64) -> f32 {
    through_memory!(value) as f32
}

fn widen(value: f32) -> f64 {
    f64::from(through_memory!(value))
}

fn root(value: f64) -> f64 {
    through_memory!(value).sqrt()
}

fn is_nan(value: f64) -> bool {
    through_memory!(value).is_nan()
}

fn is_single_nan(value: f32) -> bool {
    through_memory!(value).is_nan()
}

fn not_a_number() -> f64 {
    through_memory!(0.0_f64) / 0.0
}

fn truncate(value: f64) -> i32 {
    through_memory!(value) as i32
}

fn truncate_wide(value: f64) -> u64 {
    through_memory!(value) as u64
}

fn from_integer(value: i64) -> f64 {
    through_memory!(0.0_f64) + value as f64
}

pub fn main() {
    let doubles = [
        0.0_f64,
        -0.0,
        1.5,
        -2.25,
        0.1,
        f64::MIN_POSITIVE,
        5e-324,
        f64::MAX,
        f64::MIN,
        f64::EPSILON,
        9_007_199_254_740_993.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    for value in doubles {
        println!(
            "f64 {:?}: bits {:#018x} halve {:?} root {:?} narrow {:?} nan {}",
            value,
            bits_of(value),
            halve(value),
            root(value),
            narrow(value),
            is_nan(value)
        );
    }
    for bits in [
        0_u64,
        0x8000_0000_0000_0000,
        0x3FF0_0000_0000_0001,
        0x7FEF_FFFF_FFFF_FFFF,
        0x0000_0000_0000_0001,
        0x7FF0_0000_0000_0000,
        0xFFF0_0000_0000_0000,
    ] {
        println!("bits {:#018x}: f64 {:?}", bits, from_bits(bits));
    }
    let singles = [
        0.0_f32,
        -0.0,
        0.1,
        16_777_216.0,
        16_777_217.0,
        f32::MIN_POSITIVE,
        1e-45,
        f32::MAX,
        f32::MIN,
        f32::EPSILON,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ];
    for value in singles {
        println!(
            "f32 {:?}: bits {:#010x} widen {:?} nan {}",
            value,
            single_bits_of(value),
            widen(value),
            is_single_nan(value)
        );
    }
    for bits in [
        0_u32,
        0x8000_0000,
        0x3F80_0001,
        0x7F7F_FFFF,
        1,
        0x7F80_0000,
        0xFF80_0000,
    ] {
        println!("bits {:#010x}: f32 {:?}", bits, single_from_bits(bits));
    }
    println!(
        "single arithmetic: {:?} {:?} {:?} {:?}",
        add_singles(0.1, 0.2),
        add_singles(16_777_216.0, 1.0),
        multiply_singles(f32::MAX, 2.0),
        multiply_singles(1e-30, 1e-30)
    );
    println!(
        "nan: {} {} {:?} {:?}",
        is_nan(f64::NAN),
        is_single_nan(f32::NAN),
        not_a_number(),
        halve(f64::NAN)
    );
    for value in [
        0.9_f64,
        -0.9,
        2_147_483_647.9,
        -2_147_483_648.9,
        3e9,
        -3e9,
        f64::NAN,
    ] {
        println!(
            "truncate {:?}: {} {}",
            value,
            truncate(value),
            truncate_wide(value)
        );
    }
    println!(
        "from integers: {:?} {:?} {:?}",
        from_integer(9_007_199_254_740_993),
        from_integer(i64::MIN),
        from_integer(i64::MAX)
    );
}
