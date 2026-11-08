//! Covers: fixtures::bin::binary_result_err.
//! A `main` that returns `Err` reports the error's `Debug` and ends with failure.

fn main() -> Result<(), &'static str> {
    println!("result: err");
    Err("requested failure")
}
