//! What came in a version of the platform, reached with the token that proves the platform the
//! program runs on has it.

use rydshift::apple::available::Since26_0;
use rydshift::apple::foundation::NsDateComponents;
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let components = NsDateComponents::new(platform);
    match Since26_0::detect(platform) {
        Some(since) => {
            println!("{}", components.is_repeated_day(since));
            components.set_is_repeated_day(since, true);
            println!("{}", components.is_repeated_day(since));
        }
        None => println!("older than 26.0"),
    }
}
