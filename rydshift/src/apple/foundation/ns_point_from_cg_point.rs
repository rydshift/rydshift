// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSPointFromCGPoint(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSPointFromCGPoint(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_point_from_cg_point(platform: Platform, cgpoint: CgPoint) -> CgPoint {
    let _ = cgpoint;
    platform.never()
}

/// `Foundation.NSPointFromString(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSPointFromString(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_point_from_string(platform: Platform, a_string: &str) -> CgPoint {
    let _ = a_string;
    platform.never()
}

/// `Foundation.NSPointInRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSPointInRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_point_in_rect(platform: Platform, a_point: CgPoint, a_rect: CgRect) -> bool {
    let _ = (a_point, a_rect);
    platform.never()
}

/// `Foundation.NSPointToCGPoint(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSPointToCGPoint(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_point_to_cg_point(platform: Platform, nspoint: CgPoint) -> CgPoint {
    let _ = nspoint;
    platform.never()
}

/// `Foundation.NSRectFromCGRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSRectFromCGRect(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_rect_from_cg_rect(platform: Platform, cgrect: CgRect) -> CgRect {
    let _ = cgrect;
    platform.never()
}

/// `Foundation.NSRectFromString(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSRectFromString(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_rect_from_string(platform: Platform, a_string: &str) -> CgRect {
    let _ = a_string;
    platform.never()
}

/// `Foundation.NSRectToCGRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSRectToCGRect(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_rect_to_cg_rect(platform: Platform, nsrect: CgRect) -> CgRect {
    let _ = nsrect;
    platform.never()
}

/// `Foundation.NSSizeFromCGSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSSizeFromCGSize(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_size_from_cg_size(platform: Platform, cgsize: CgSize) -> CgSize {
    let _ = cgsize;
    platform.never()
}

/// `Foundation.NSSizeFromString(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSSizeFromString(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_size_from_string(platform: Platform, a_string: &str) -> CgSize {
    let _ = a_string;
    platform.never()
}

/// `Foundation.NSSizeToCGSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSSizeToCGSize(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_size_to_cg_size(platform: Platform, nssize: CgSize) -> CgSize {
    let _ = nssize;
    platform.never()
}

/// `Foundation.NSStringFromPoint(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSStringFromPoint(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_string_from_point(platform: Platform, a_point: CgPoint) -> String {
    let _ = a_point;
    platform.never()
}

/// `Foundation.NSStringFromRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSStringFromRect(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_string_from_rect(platform: Platform, a_rect: CgRect) -> String {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSStringFromSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSStringFromSize(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_string_from_size(platform: Platform, a_size: CgSize) -> String {
    let _ = a_size;
    platform.never()
}

/// `Foundation.NSUnionRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSUnionRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_union_rect(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> CgRect {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSWidth(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSWidth(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_width(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSHFSTypeOfFile(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSHFSTypeOfFile(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn nshfs_type_of_file(platform: Platform, full_file_path: Option<&str>) -> Option<String> {
    let _ = full_file_path;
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
