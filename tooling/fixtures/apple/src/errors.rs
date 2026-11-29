//! A binding that throws: what it gives, or what it threw.

use rydshift::apple::foundation::NsRange;
use rydshift::apple::host::Platform;

use crate::bound::{
    NsRegularExpression, NsRegularExpressionMatchingOptions, NsRegularExpressionOptions,
};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    match NsRegularExpression::with_pattern_options(platform, "a+", NsRegularExpressionOptions(0)) {
        Ok(expression) => println!(
            "{}",
            expression.number_of_matches(
                "caab aaa",
                NsRegularExpressionMatchingOptions(0),
                NsRange {
                    location: 0,
                    length: 8
                }
            )
        ),
        Err(_) => println!("rejected"),
    }
    match NsRegularExpression::with_pattern_options(platform, "(", NsRegularExpressionOptions(0)) {
        Ok(_) => println!("compiled"),
        Err(error) => println!("rejected: {}", !error.localized_description().is_empty()),
    }
}
