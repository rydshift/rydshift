//! What a type has of its own, and a module: a static property read and written, a static
//! method and a function.

use rydshift::apple::foundation::{
    NsString, NsTimeZone, ProcessInfo, TimeZone, ns_temporary_directory,
};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    println!(
        "{}",
        ProcessInfo::the_process_info(platform).processor_count() > 0
    );
    println!("{}", !ns_temporary_directory(platform).is_empty());
    println!("{}", NsString::path(platform, &["a", "b", "c"]));
    match TimeZone::with_identifier(platform, "UTC") {
        Some(zone) => {
            NsTimeZone::set_default(platform, &zone);
            println!("{}", NsTimeZone::default(platform).identifier());
        }
        None => println!("no zone"),
    }
    println!(
        "{}",
        TimeZone::with_identifier(platform, "Not/AZone").is_none()
    );
    println!(
        "{:?}",
        NsTimeZone::with_name(platform, "UTC").map(|zone| zone.name())
    );
    println!("{}", NsTimeZone::with_name(platform, "Not/AZone").is_none());
}
