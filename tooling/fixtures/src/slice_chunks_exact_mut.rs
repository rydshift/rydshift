//! Exact mutable chunks visit only whole windows, in either direction, and change the source.

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "this fixture exercises the dynamically sized chunks_exact_mut operation"
)]
pub fn main() {
    let mut values = [1_u8, 2, 3, 4, 5, 6, 7, 8];
    let chunks = values.chunks_exact_mut(3);
    println!("{}", chunks.len());
    for chunk in chunks.rev() {
        println!("{chunk:?}");
        chunk.reverse();
    }
    println!("{values:?}");
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "this fixture exercises chunks_exact_mut's zero-size panic"
)]
pub fn panic_case_zero_size() {
    let mut values = [1_u8];
    let _ = values.chunks_exact_mut(0);
}
