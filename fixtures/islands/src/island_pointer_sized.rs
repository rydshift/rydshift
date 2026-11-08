//! Island functions that take and give `usize` and `isize`: an island's pointers are as wide as
//! those of the program it was analysed as, so a pointer-sized integer is the same value on both
//! sides, at its edges, past 2^53, inside sequences and structs, and as the island's own answers
//! to what depends on the width of a pointer.

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

fn bump(value: usize) -> usize {
    through_memory!(value).wrapping_add(1)
}

fn bump_signed(value: isize) -> isize {
    through_memory!(value).wrapping_add(1)
}

fn largest() -> usize {
    through_memory!(usize::MAX)
}

fn lowest() -> isize {
    through_memory!(isize::MIN)
}

/// The capacity of a vector of zero-sized values, which is the widest `usize` there is.
fn units_capacity() -> usize {
    let units: Vec<()> = Vec::new();
    through_memory!(units.capacity())
}

fn pointer_bytes() -> usize {
    through_memory!(size_of::<usize>())
}

fn total_sizes(sizes: Vec<(u8, usize)>) -> u64 {
    // The slice is read back, which copies no owner of the vector's memory.
    let sizes: &[(u8, usize)] = through_memory!(sizes.as_slice());
    sizes.iter().fold(0_u64, |total, (weight, size)| {
        let size = u64::try_from(*size).unwrap_or(u64::MAX);
        total.wrapping_add(u64::from(*weight).wrapping_mul(size))
    })
}

pub struct Span {
    pub start: isize,
    pub length: u32,
}

fn span_end(span: &Span) -> isize {
    through_memory!(span.start).wrapping_add(isize::try_from(span.length).unwrap_or(isize::MAX))
}

fn halves(value: usize) -> Vec<usize> {
    let value = through_memory!(value);
    vec![value / 2, value - value / 2]
}

pub fn main() {
    let unsigned = [
        0_usize,
        1,
        0xFFFF_FFFF,
        0x1_0000_0000,
        9_007_199_254_740_991,
        9_007_199_254_740_992,
        9_007_199_254_740_993,
        usize::MAX - 1,
        usize::MAX,
    ];
    for value in unsigned {
        println!(
            "usize {value}: bump {} halves {:?}",
            bump(value),
            halves(value)
        );
    }
    let signed = [
        isize::MIN,
        isize::MIN + 1,
        -9_007_199_254_740_993,
        -1,
        0,
        9_007_199_254_740_993,
        isize::MAX,
    ];
    for value in signed {
        println!("isize {value}: bump {}", bump_signed(value));
    }
    println!("edges: {} {}", largest(), lowest());
    println!(
        "units capacity {}, pointer bytes {}",
        units_capacity(),
        pointer_bytes()
    );
    println!(
        "sizes {}",
        total_sizes(vec![(1, 2), (3, 0x1_0000_0000), (2, usize::MAX)])
    );
    println!(
        "spans {} {}",
        span_end(&Span {
            start: -5,
            length: 3
        }),
        span_end(&Span {
            start: isize::MAX,
            length: 1
        })
    );
}
