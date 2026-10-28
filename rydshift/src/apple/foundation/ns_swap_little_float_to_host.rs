// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSwapLittleFloatToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLittleFloatToHost(_:)")
)]
pub fn ns_swap_little_float_to_host(platform: Platform, x: NsSwappedFloat) -> f32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapLittleIntToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLittleIntToHost(_:)")
)]
pub fn ns_swap_little_int_to_host(platform: Platform, x: u32) -> u32 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapLittleLongLongToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLittleLongLongToHost(_:)")
)]
pub fn ns_swap_little_long_long_to_host(platform: Platform, x: u64) -> u64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapLittleShortToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLittleShortToHost(_:)")
)]
pub fn ns_swap_little_short_to_host(platform: Platform, x: u16) -> u16 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSSwapLongLong(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapLongLong(_:)")
)]
pub fn ns_swap_long_long(platform: Platform, inv: u64) -> u64 {
    let _ = inv;
    platform.never()
}

/// `Foundation.NSSwapShort(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSSwapShort(_:)")
)]
pub fn ns_swap_short(platform: Platform, inv: u16) -> u16 {
    let _ = inv;
    platform.never()
}

/// `Foundation.NSLogPageSize()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSLogPageSize()")
)]
pub fn ns_log_page_size(platform: Platform) -> isize {
    platform.never()
}

/// `Foundation.NSPageSize()`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.NSPageSize()"))]
pub fn ns_page_size(platform: Platform) -> isize {
    platform.never()
}

/// `Foundation.NSRoundDownToMultipleOfPageSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSRoundDownToMultipleOfPageSize(_:)")
)]
pub fn ns_round_down_to_multiple_of_page_size(platform: Platform, bytes: isize) -> isize {
    let _ = bytes;
    platform.never()
}

/// `Foundation.NSRoundUpToMultipleOfPageSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSRoundUpToMultipleOfPageSize(_:)")
)]
pub fn ns_round_up_to_multiple_of_page_size(platform: Platform, bytes: isize) -> isize {
    let _ = bytes;
    platform.never()
}
