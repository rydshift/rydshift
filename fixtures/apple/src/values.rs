//! Structures written through `&mut`: a mutating method, a subscript and an optional property.

use rydshift::apple::foundation::{IndexPath, UrlComponents};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let mut path = IndexPath::new(platform);
    for index in [3, 1, 4] {
        path.append_isize(index);
    }
    println!("{} {}", path.count(), path.get(1));
    path.set(1, 9);
    println!("{} {} {}", path.get(0), path.get(1), path.get(2));
    match UrlComponents::with_string(platform, "https://example.com/path") {
        Some(mut components) => {
            components.set_host(Some("rust-lang.org"));
            println!("{:?}", components.string());
            components.set_host(None);
            println!("{:?}", components.host());
        }
        None => println!("no components"),
    }
}
