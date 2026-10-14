//! Functions the package's `rydshift.toml` sets aside for the island by name. Nothing in them
//! needs one: they run there because the build says so, and behave as they would anywhere.

/// A checksum of bytes, set aside by its path.
pub fn checksum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(17_u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u32::from(*byte))
    })
}

/// A module set aside whole: every function in it, and in the modules in it.
pub mod kernels {
    pub fn dot(left: &[f64], right: &[f64]) -> f64 {
        left.iter()
            .zip(right)
            .map(|(left, right)| left * right)
            .sum()
    }

    pub fn scale(values: &mut [f64], by: f64) {
        for value in values.iter_mut() {
            *value *= by;
        }
    }

    pub mod checked {
        /// The element at `index`, which panics past the end as indexing does.
        pub fn at(values: &[u32], index: u32) -> u32 {
            values[index as usize]
        }
    }
}

/// A running total; only its `add` is set aside.
pub struct Accumulator {
    total: u64,
    count: u32,
}

impl Accumulator {
    pub fn empty() -> Accumulator {
        Accumulator { total: 0, count: 0 }
    }

    pub fn add(&mut self, value: u32) -> u64 {
        self.total += u64::from(value);
        self.count += 1;
        self.total
    }

    pub fn mean(&self) -> f64 {
        self.total as f64 / f64::from(self.count)
    }
}

pub fn main() {
    println!("checksum {}", checksum(b"rydshift"));
    println!("checksum of nothing {}", checksum(&[]));
    println!("dot {}", kernels::dot(&[1.5, 2.0, -3.0], &[2.0, 0.25, 1.0]));
    let mut values = vec![1.0, -2.5, 4.0];
    kernels::scale(&mut values, 1.5);
    println!("scaled {values:?}");
    println!("third {}", kernels::checked::at(&[7, 8, 9], 2));
    let mut accumulator = Accumulator::empty();
    for value in [3, 4, 5] {
        println!("total {}", accumulator.add(value));
    }
    println!("mean {}", accumulator.mean());
}

pub fn panic_case_past_the_end_in_a_module_set_aside() {
    println!("before");
    kernels::checked::at(&[1, 2], 5);
}
