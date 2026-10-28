//! A structure of Swift's: a failable initializer, an optional and an array it gives.

use rydshift::apple::host::Platform;

use crate::foundation::Url;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    match Url::parse(platform, "https://example.com/a/b.txt?q=1") {
        Some(url) => {
            println!("{:?}", url.host());
            println!("{:?}", url.path_components());
            println!("{}", url.last_path_component());
        }
        None => println!("no url"),
    }
    println!("{}", Url::parse(platform, "").is_some());
}
