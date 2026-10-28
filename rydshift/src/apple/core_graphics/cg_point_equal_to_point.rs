// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPointEqualToPoint(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPointEqualToPoint(_:_:)")
)]
pub fn cg_point_equal_to_point(platform: Platform, point_1: CgPoint, point_2: CgPoint) -> bool {
    let _ = (point_1, point_2);
    platform.never()
}

/// `CoreGraphics.CGPointMake(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPointMake(_:_:)")
)]
pub fn cg_point_make(platform: Platform, x: f64, y: f64) -> CgPoint {
    let _ = (x, y);
    platform.never()
}

/// `CoreGraphics.CGRectContainsPoint(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectContainsPoint(_:_:)")
)]
pub fn cg_rect_contains_point(platform: Platform, rect: CgRect, point: CgPoint) -> bool {
    let _ = (rect, point);
    platform.never()
}

/// `CoreGraphics.CGRectContainsRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectContainsRect(_:_:)")
)]
pub fn cg_rect_contains_rect(platform: Platform, rect_1: CgRect, rect_2: CgRect) -> bool {
    let _ = (rect_1, rect_2);
    platform.never()
}

/// `CoreGraphics.CGRectEqualToRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectEqualToRect(_:_:)")
)]
pub fn cg_rect_equal_to_rect(platform: Platform, rect_1: CgRect, rect_2: CgRect) -> bool {
    let _ = (rect_1, rect_2);
    platform.never()
}

/// `CoreGraphics.CGRectGetHeight(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetHeight(_:)")
)]
pub fn cg_rect_get_height(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMaxX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMaxX(_:)")
)]
pub fn cg_rect_get_max_x(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMaxY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMaxY(_:)")
)]
pub fn cg_rect_get_max_y(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMidX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMidX(_:)")
)]
pub fn cg_rect_get_mid_x(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMidY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMidY(_:)")
)]
pub fn cg_rect_get_mid_y(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMinX(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMinX(_:)")
)]
pub fn cg_rect_get_min_x(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetMinY(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetMinY(_:)")
)]
pub fn cg_rect_get_min_y(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectGetWidth(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectGetWidth(_:)")
)]
pub fn cg_rect_get_width(platform: Platform, rect: CgRect) -> f64 {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectInset(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectInset(_:_:_:)")
)]
pub fn cg_rect_inset(platform: Platform, rect: CgRect, dx: f64, dy: f64) -> CgRect {
    let _ = (rect, dx, dy);
    platform.never()
}

/// `CoreGraphics.CGRectIntegral(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIntegral(_:)")
)]
pub fn cg_rect_integral(platform: Platform, rect: CgRect) -> CgRect {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectIntersection(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIntersection(_:_:)")
)]
pub fn cg_rect_intersection(platform: Platform, r_1: CgRect, r_2: CgRect) -> CgRect {
    let _ = (r_1, r_2);
    platform.never()
}

/// `CoreGraphics.CGRectIntersectsRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIntersectsRect(_:_:)")
)]
pub fn cg_rect_intersects_rect(platform: Platform, rect_1: CgRect, rect_2: CgRect) -> bool {
    let _ = (rect_1, rect_2);
    platform.never()
}

/// `CoreGraphics.CGRectIsEmpty(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIsEmpty(_:)")
)]
pub fn cg_rect_is_empty(platform: Platform, rect: CgRect) -> bool {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectIsInfinite(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIsInfinite(_:)")
)]
pub fn cg_rect_is_infinite(platform: Platform, rect: CgRect) -> bool {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectIsNull(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectIsNull(_:)")
)]
pub fn cg_rect_is_null(platform: Platform, rect: CgRect) -> bool {
    let _ = rect;
    platform.never()
}
