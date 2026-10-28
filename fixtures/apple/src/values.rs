//! Structures written through `&mut`: a subscript and an optional property.

use rydshift::apple::host::Platform;

use crate::foundation::{IndexPath, UrlComponents};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let mut path = IndexPath::new(platform, &[3, 1, 4]);
    println!("{} {}", path.count(), path.get(1));
    path.set(1, 9);
    println!("{} {} {}", path.get(0), path.get(1), path.get(2));
    match UrlComponents::parse(platform, "https://example.com/path") {
        Some(mut components) => {
            components.set_host(Some("rust-lang.org"));
            println!("{:?}", components.string());
            components.set_host(None);
            println!("{:?}", components.host());
        }
        None => println!("no components"),
    }
}
