// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMakeRect(_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMakeRect(_:_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_make_rect(platform: Platform, x: f64, y: f64, w: f64, h: f64) -> CgRect {
    let _ = (x, y, w, h);
    platform.never()
}

/// `Foundation.NSMakeSize(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMakeSize(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_make_size(platform: Platform, w: f64, h: f64) -> CgSize {
    let _ = (w, h);
    platform.never()
}

/// `Foundation.NSMaxX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMaxX(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_max_x(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMaxY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMaxY(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_max_y(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMidX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMidX(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_mid_x(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMidY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMidY(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_mid_y(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMinX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMinX(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_min_x(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMinY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMinY(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_min_y(platform: Platform, a_rect: CgRect) -> f64 {
    let _ = a_rect;
    platform.never()
}

/// `Foundation.NSMouseInRect(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSMouseInRect(_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_mouse_in_rect(
    platform: Platform,
    a_point: CgPoint,
    a_rect: CgRect,
    flipped: bool,
) -> bool {
    let _ = (a_point, a_rect, flipped);
    platform.never()
}

/// `Foundation.NSOffsetRect(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "Foundation.NSOffsetRect(_:_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn ns_offset_rect(platform: Platform, a_rect: CgRect, d_x: f64, d_y: f64) -> CgRect {
    let _ = (a_rect, d_x, d_y);
    platform.never()
}
