//! Covers: fixtures::bin::binary_infallible_main.
//! A `main` that returns a `Result` whose error cannot exist.

fn main() -> Result<(), std::convert::Infallible> {
    println!("nothing can fail");
    Ok(())
}
