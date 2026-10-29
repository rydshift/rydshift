//! Enums of Swift's whose cases hold nothing, as a Rust enum each way: one given back, and one
//! handed over.

use rydshift::apple::foundation::Locale;
use rydshift::apple::host::Platform;

use crate::bound::{FileUrl, UrlDirectoryHint};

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
        let url = FileUrl::with_file_path(platform, "/tmp/a", hint, None);
        println!("{hint:?} {}", url.has_directory_path());
    }
}
