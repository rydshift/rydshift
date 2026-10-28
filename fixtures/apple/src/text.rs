//! Text through `NSString`: Rust's text handed over and given back, a count, an array of text,
//! a case of an enum of Swift's, a set of options and a record.

use rydshift::apple::host::Platform;

use crate::foundation::{CompareOptions, NsString, Order};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let text = NsString::new(platform, "Hello, Swift");
    println!("{}", text.length());
    println!("{}", text.uppercased());
    println!("{:?}", text.components(", "));
    println!("{:?}", text.compare("Hello, Rust"));
    println!(
        "{:?}",
        text.compare_with("hello, swift", CompareOptions::CASE_INSENSITIVE)
    );
    println!(
        "{} {} {}",
        text.compare("Hello, Swiftly") == Order::Ascending,
        text.compare("Hello, Swift") == Order::Same,
        text.compare("Hello, Rust") == Order::Descending
    );
    let found = text.range_of("Swift");
    println!("{} {}", found.location, found.length);
    let missing = text.range_of("Rust");
    println!("{} {}", missing.location, missing.length);
    println!("{}", text.substring_to(5));
}

/// A count past what Swift's `Int` holds, which no framework can be handed.
pub fn panic_case_count_past_int() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let text = NsString::new(platform, "Hello");
    println!("{}", text.substring_to(usize::MAX));
}
