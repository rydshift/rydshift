//! Covers: fixtures::bin::binary_result_ok.
//! A `main` that returns `Ok` ends with success.

fn main() -> Result<(), &'static str> {
    println!("result: ok");
    Ok(())
}
