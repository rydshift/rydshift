// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSContainsRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSContainsRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_contains_rect(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> bool {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSEdgeInsetsEqual(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEdgeInsetsEqual(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_edge_insets_equal(
    platform: Platform,
    a_insets: NsEdgeInsets,
    b_insets: NsEdgeInsets,
) -> bool {
    let _ = (a_insets, b_insets);
    platform.never()
}

/// `Foundation.NSEdgeInsetsMake(_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEdgeInsetsMake(_:_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_edge_insets_make(
    platform: Platform,
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
) -> NsEdgeInsets {
    let _ = (top, left, bottom, right);
    platform.never()
}

/// `Foundation.NSEqualPoints(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEqualPoints(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_equal_points(platform: Platform, a_point: CgPoint, b_point: CgPoint) -> bool {
    let _ = (a_point, b_point);
    platform.never()
}
