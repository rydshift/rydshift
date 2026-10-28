// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSHostByteOrder()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSHostByteOrder()")
)]
pub fn ns_host_byte_order(platform: Platform) -> isize {
    platform.never()
}

/// `Foundation.NSSwapBigDoubleToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapBigDoubleToHost(_:)")
)]
pub fn ns_swap_big_double_to_host(platform: Platform, x: NsSwappedDouble) -> f64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapBigFloatToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapBigFloatToHost(_:)")
)]
pub fn ns_swap_big_float_to_host(platform: Platform, x: NsSwappedFloat) -> f32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapBigIntToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapBigIntToHost(_:)")
)]
pub fn ns_swap_big_int_to_host(platform: Platform, x: u32) -> u32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapBigLongLongToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapBigLongLongToHost(_:)")
)]
pub fn ns_swap_big_long_long_to_host(platform: Platform, x: u64) -> u64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapBigShortToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapBigShortToHost(_:)")
)]
pub fn ns_swap_big_short_to_host(platform: Platform, x: u16) -> u16 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapDouble(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapDouble(_:)")
)]
pub fn ns_swap_double(platform: Platform, x: NsSwappedDouble) -> NsSwappedDouble {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapFloat(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapFloat(_:)")
)]
pub fn ns_swap_float(platform: Platform, x: NsSwappedFloat) -> NsSwappedFloat {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostDoubleToBig(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostDoubleToBig(_:)")
)]
pub fn ns_swap_host_double_to_big(platform: Platform, x: f64) -> NsSwappedDouble {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostDoubleToLittle(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostDoubleToLittle(_:)")
)]
pub fn ns_swap_host_double_to_little(platform: Platform, x: f64) -> NsSwappedDouble {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostFloatToBig(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostFloatToBig(_:)")
)]
pub fn ns_swap_host_float_to_big(platform: Platform, x: f32) -> NsSwappedFloat {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostFloatToLittle(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostFloatToLittle(_:)")
)]
pub fn ns_swap_host_float_to_little(platform: Platform, x: f32) -> NsSwappedFloat {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostIntToBig(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostIntToBig(_:)")
)]
pub fn ns_swap_host_int_to_big(platform: Platform, x: u32) -> u32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostIntToLittle(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostIntToLittle(_:)")
)]
pub fn ns_swap_host_int_to_little(platform: Platform, x: u32) -> u32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostLongLongToBig(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostLongLongToBig(_:)")
)]
pub fn ns_swap_host_long_long_to_big(platform: Platform, x: u64) -> u64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostLongLongToLittle(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostLongLongToLittle(_:)")
)]
pub fn ns_swap_host_long_long_to_little(platform: Platform, x: u64) -> u64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostShortToBig(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostShortToBig(_:)")
)]
pub fn ns_swap_host_short_to_big(platform: Platform, x: u16) -> u16 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapHostShortToLittle(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapHostShortToLittle(_:)")
)]
pub fn ns_swap_host_short_to_little(platform: Platform, x: u16) -> u16 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapInt(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.NSSwapInt(_:)"))]
pub fn ns_swap_int(platform: Platform, inv: u32) -> u32 {
    let _ = inv;
    platform.never()
}

/// `Foundation.NSSwapLittleDoubleToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLittleDoubleToHost(_:)")
)]
pub fn ns_swap_little_double_to_host(platform: Platform, x: NsSwappedDouble) -> f64 {
    let _ = x;
    platform.never()
}
