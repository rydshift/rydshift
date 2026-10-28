// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSEqualRects(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEqualRects(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_equal_rects(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> bool {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSEqualSizes(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSEqualSizes(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_equal_sizes(platform: Platform, a_size: CgSize, b_size: CgSize) -> bool {
    let _ = (a_size, b_size);
    platform.never()
}

/// `Foundation.NSHeight(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSHeight(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_height(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSInsetRect(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSInsetRect(_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_inset_rect(platform: Platform, a_rect: CgRect, d_x: f64, d_y: f64) -> CgRect {
    let _ = (a_rect, d_x, d_y);
    platform.never()
}

/// `Foundation.NSIntegralRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSIntegralRect(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_integral_rect(platform: Platform, a_rect: CgRect) -> CgRect {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSIntersectionRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSIntersectionRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_intersection_rect(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> CgRect {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSIntersectsRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSIntersectsRect(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_intersects_rect(platform: Platform, a_rect: CgRect, b_rect: CgRect) -> bool {
    let _ = (a_rect, b_rect);
    platform.never()
}

/// `Foundation.NSIsEmptyRect(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSIsEmptyRect(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_is_empty_rect(platform: Platform, a_rect: CgRect) -> bool {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMakePoint(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMakePoint(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_make_point(platform: Platform, x: f64, y: f64) -> CgPoint {
    let _ = (x, y);
    platform.never()
}
