//! Covers: fixtures::bin::binary_result_question_mark.
//! `?` in a module of a binary, and in its `main`, which ends at the first error.

use std::num::ParseIntError;

mod parsing {
    use std::num::ParseIntError;

    pub fn total(parts: &[&str]) -> Result<i32, ParseIntError> {
        let mut sum = 0;
        for part in parts {
            sum += part.parse::<i32>()?;
        }
        Ok(sum)
    }
}

fn main() -> Result<(), ParseIntError> {
    println!("total {}", parsing::total(&["1", "20", "300"])?);
    println!("total {}", parsing::total(&["4", "x5"])?);
    println!("not reached");
    Ok(())
}
