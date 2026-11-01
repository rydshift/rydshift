// What a compound assignment by an operator of `NonZero` cannot be here: one to a place a call or
// an index computes, which Rust evaluates before the value.

use std::num::NonZero;

fn first() -> usize {
    0
}

pub fn indexed(values: &mut [u32; 2], divisor: NonZero<u32>) {
    values[first()] /= divisor;
    //~^ ERROR a compound assignment by an operator of `NonZero` to a place computed by a call or an index
}
