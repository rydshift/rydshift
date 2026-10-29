// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.pow(_:_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "Foundation.pow(_:_:)"))]
pub fn pow(platform: Platform, x: &Decimal, y: isize) -> Decimal {
    let _ = (x, y);
    platform.never()
}

/// `Foundation.NSLocalizedString(_:tableName:bundle:value:comment:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSLocalizedString(_:tableName:bundle:value:comment:)"
    )
)]
pub fn ns_localized_string(
    platform: Platform,
    key: &str,
    table_name: Option<&str>,
    bundle: &Bundle,
    value: &str,
    comment: &str,
) -> String {
    let _ = (key, table_name, bundle, value, comment);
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

/// `Foundation.NSConvertHostDoubleToSwapped(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSConvertHostDoubleToSwapped(_:)")
)]
pub fn ns_convert_host_double_to_swapped(platform: Platform, x: f64) -> NsSwappedDouble {
    let _ = x;
    platform.never()
}

/// `Foundation.NSConvertHostFloatToSwapped(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSConvertHostFloatToSwapped(_:)")
)]
pub fn ns_convert_host_float_to_swapped(platform: Platform, x: f32) -> NsSwappedFloat {
    let _ = x;
    platform.never()
}

/// `Foundation.NSConvertSwappedDoubleToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSConvertSwappedDoubleToHost(_:)")
)]
pub fn ns_convert_swapped_double_to_host(platform: Platform, x: NsSwappedDouble) -> f64 {
    let _ = x;
    platform.never()
}

/// `Foundation.NSConvertSwappedFloatToHost(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "Foundation.NSConvertSwappedFloatToHost(_:)")
)]
pub fn ns_convert_swapped_float_to_host(platform: Platform, x: NsSwappedFloat) -> f32 {
    let _ = x;
    platform.never()
}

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
