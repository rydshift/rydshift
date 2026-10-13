//! Arithmetic that goes through the runtime's numeric namespaces.

pub fn i32_checked() -> i32 {
    let mut total: i32 = 0;
    let mut index: i32 = 0;
    while index < 100_000 {
        total = (total + index % 7) % 1_000_003;
        index += 1;
    }
    total
}

pub fn i32_wrapping() -> i32 {
    let mut total: i32 = 17;
    let mut index: i32 = 0;
    while index < 100_000 {
        total = total.wrapping_mul(31).wrapping_add(index);
        index += 1;
    }
    total
}

pub fn u8_wrapping() -> u8 {
    let mut value: u8 = 1;
    let mut index: u32 = 0;
    while index < 100_000 {
        value = value.wrapping_mul(5).wrapping_add(3);
        index += 1;
    }
    value
}

pub fn u32_bits() -> u32 {
    let mut state: u32 = 2_463_534_242;
    let mut ones: u32 = 0;
    let mut index: u32 = 0;
    while index < 50_000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        ones = ones.wrapping_add(state.count_ones());
        index += 1;
    }
    ones
}

pub fn usize_indexing() -> usize {
    let mut values: Vec<usize> = Vec::new();
    let mut index: usize = 0;
    while index < 1_000 {
        values.push(index * 3);
        index += 1;
    }
    let mut total: usize = 0;
    let mut round: usize = 0;
    while round < 50 {
        let mut position: usize = 0;
        while position < values.len() {
            total += values[position];
            position += 1;
        }
        round += 1;
    }
    total
}

pub fn i64_arithmetic() -> i64 {
    let mut total: i64 = 1;
    let mut index: i64 = 0;
    while index < 20_000 {
        total = (total * 31 + index) % 1_000_000_007;
        index += 1;
    }
    total
}

pub fn u64_hash() -> u64 {
    let mut hash: u64 = 14_695_981_039_346_656_037;
    let mut index: u64 = 0;
    while index < 20_000 {
        hash ^= index & 255;
        hash = hash.wrapping_mul(1_099_511_628_211);
        index += 1;
    }
    hash
}

pub fn checked_options() -> i32 {
    let mut overflowed: i32 = 0;
    let mut value: i32 = 1;
    let mut index: i32 = 0;
    while index < 50_000 {
        match value.checked_mul(3) {
            Some(next) => value = next,
            None => {
                overflowed += 1;
                value = 1;
            }
        }
        index += 1;
    }
    overflowed
}

pub fn f64_math() -> f64 {
    let mut total: f64 = 0.0;
    let mut index: u32 = 1;
    while index < 20_000 {
        let value = f64::from(index);
        total += value.sqrt() + value.sin() * value.ln();
        index += 1;
    }
    total
}

pub fn format_integers() -> usize {
    let mut length: usize = 0;
    let mut index: i32 = -5_000;
    while index < 5_000 {
        length += format!("{index}").len();
        index += 1;
    }
    length
}

pub fn parse_integers() -> i32 {
    let mut total: i32 = 0;
    let mut index: i32 = 0;
    while index < 5_000 {
        let text = format!("{index}");
        total = total.wrapping_add(text.parse::<i32>().unwrap_or(0));
        index += 1;
    }
    total
}
