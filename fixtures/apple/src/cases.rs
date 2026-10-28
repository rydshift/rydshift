//! Enums of Swift's whose cases hold nothing, as a Rust enum each way: one given back, and one
//! handed over.

use rydshift::apple::foundation::{Locale, Url, UrlDirectoryHint};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    for identifier in ["en_US", "en_GB"] {
        let locale = Locale::with_identifier(platform, identifier);
        println!("{identifier} {:?}", locale.first_day_of_week());
    }
    for hint in [
        UrlDirectoryHint::IsDirectory,
        UrlDirectoryHint::NotDirectory,
    ] {
        let url = Url::with_file_path_directory_hint_relative_to(platform, "/tmp/a", hint, None);
        println!("{hint:?} {}", url.has_directory_path());
    }
}
