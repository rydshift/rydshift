//! Rust characters handed to Swift and given back, including a non-BMP scalar.

use rydshift::apple::host::Platform;

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "RydshiftApple.bridgedCharacter(_:)")
)]
fn bridged_character(platform: Platform, value: char) -> char {
    let _ = value;
    platform.never()
}

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    println!(
        "{} {}",
        bridged_character(platform, 'A'),
        bridged_character(platform, '😀')
    );
}
