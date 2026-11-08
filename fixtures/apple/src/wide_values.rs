//! A 128-bit integer crosses to Swift as Swift's own, and a tuple of one part as the part, which
//! is all Swift's tuple of one part is.

use rydshift::apple::host::Platform;

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "RydshiftApple.bridgedWide(_:_:)")
)]
fn bridged_wide(platform: Platform, signed: i128, unsigned: u128) -> (i128, u128) {
    let _ = (signed, unsigned);
    platform.never()
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "RydshiftApple.bridgedSingle(_:)")
)]
fn bridged_single(platform: Platform, value: (u32,)) -> (u32,) {
    let _ = value;
    platform.never()
}

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let (signed, unsigned) = bridged_wide(platform, i128::MIN, u128::MAX);
    println!("{signed} {unsigned}");
    let (single,) = bridged_single(platform, (7,));
    println!("{single}");
}
