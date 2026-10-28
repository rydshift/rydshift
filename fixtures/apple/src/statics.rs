//! What a type has of its own, and a module: a static property read and written, a static
//! method and a function.

use rydshift::apple::host::Platform;

use crate::foundation::{NsString, NsTimeZone, ProcessInfo, TimeZone, temporary_directory};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    println!("{}", ProcessInfo::current(platform).processor_count() > 0);
    println!("{}", !temporary_directory(platform).is_empty());
    println!(
        "{}",
        NsString::path_with_components(platform, &["a", "b", "c"])
    );
    match TimeZone::new(platform, "UTC") {
        Some(zone) => {
            NsTimeZone::set_default_zone(platform, &zone);
            println!("{}", NsTimeZone::default_zone(platform).identifier());
        }
        None => println!("no zone"),
    }
    println!("{}", TimeZone::new(platform, "Not/AZone").is_none());
    println!(
        "{:?}",
        NsTimeZone::named(platform, "UTC").map(|zone| zone.name())
    );
    println!("{}", NsTimeZone::named(platform, "Not/AZone").is_none());
}
