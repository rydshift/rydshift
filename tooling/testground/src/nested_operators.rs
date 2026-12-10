//! Covers: fixtures::deep_expressions.
//! An expression six hundred operands deep, as a macro writes a long chain of operators.

macro_rules! xor_group {
    ($base:expr, $seed:expr, $($shift:expr),+ $(,)?) => {
        $base $(^ $seed.rotate_left($shift))+
    };
}

macro_rules! xor_64 {
    ($base:expr, $seed:expr) => {
        xor_group!(
            $base, $seed, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
            21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42,
            43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
        )
    };
}

#[expect(
    clippy::let_and_return,
    reason = "the chain is a binding's initializer, which the driver resolves as it nests"
)]
fn spread(seed: u64) -> u64 {
    let folded = xor_group!(
        xor_64!(
            xor_64!(
                xor_64!(
                    xor_64!(
                        xor_64!(
                            xor_64!(
                                xor_64!(
                                    xor_64!(
                                        xor_group!(
                                            seed, seed, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
                                            14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                                            28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41,
                                            42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55,
                                            56, 57, 58, 59, 60, 61, 62, 63,
                                        ),
                                        seed
                                    ),
                                    seed
                                ),
                                seed
                            ),
                            seed
                        ),
                        seed
                    ),
                    seed
                ),
                seed
            ),
            seed
        ),
        seed,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        15,
        16,
        17,
        18,
        19,
        20,
        21,
        22,
        23,
    );
    folded
}

pub fn main() {
    println!("{:#018x}", spread(0x9E37_79B9_7F4A_7C15));
    println!("{:#018x}", spread(1));
}
