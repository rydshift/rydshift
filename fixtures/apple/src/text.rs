//! Text through `NSString`: Rust's text handed over and given back, an array of text, a raw
//! value of an enumeration and of a set of options, and a record.

use rydshift::apple::foundation::{ComparisonResult, NsString, NsStringCompareOptions};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let text = NsString::with_string_str(platform, "Hello, Swift");
    println!("{}", text.length());
    println!("{}", text.uppercased());
    println!("{:?}", text.components_separated_by_str(", "));
    println!("{:?}", text.compare("Hello, Rust"));
    println!(
        "{:?}",
        text.compare_options("hello, swift", NsStringCompareOptions::CASE_INSENSITIVE)
    );
    println!(
        "{} {} {}",
        text.compare("Hello, Swiftly") == ComparisonResult::ORDERED_ASCENDING,
        text.compare("Hello, Swift") == ComparisonResult::ORDERED_SAME,
        text.compare("Hello, Rust") == ComparisonResult::ORDERED_DESCENDING
    );
    let found = text.range_of("Swift");
    println!("{} {}", found.location, found.length);
    let missing = text.range_of("Rust");
    println!("{} {}", missing.location, missing.length);
    println!("{}", text.substring_to(5));
}
