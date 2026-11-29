//! A structure of Swift's: a failable initializer, an optional and an array it gives.

use rydshift::apple::foundation::Url;
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    match Url::with_string(platform, "https://example.com/a/b.txt?q=1") {
        Some(url) => {
            println!("{:?}", url.host(true));
            println!("{:?}", url.path_components());
            println!("{}", url.last_path_component());
        }
        None => println!("no url"),
    }
    println!("{}", Url::with_string(platform, "").is_some());
}
