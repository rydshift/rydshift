//! A binding that throws: what it gives, or what it threw.

use rydshift::apple::host::Platform;

use crate::foundation::{MatchingOptions, NsRange, NsRegularExpression, RegexOptions};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    match NsRegularExpression::new(platform, "a+", RegexOptions(0)) {
        Ok(expression) => println!(
            "{}",
            expression.number_of_matches(
                "caab aaa",
                MatchingOptions(0),
                NsRange {
                    location: 0,
                    length: 8
                }
            )
        ),
        Err(_) => println!("rejected"),
    }
    match NsRegularExpression::new(platform, "(", RegexOptions(0)) {
        Ok(_) => println!("compiled"),
        Err(error) => println!("rejected: {}", !error.localized_description().is_empty()),
    }
}
