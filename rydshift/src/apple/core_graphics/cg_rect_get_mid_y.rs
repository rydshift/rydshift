// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `CoreGraphics.CGRectMake(_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectMake(_:_:_:_:)")
)]
pub fn cg_rect_make(platform: Platform, x: f64, y: f64, width: f64, height: f64) -> CgRect {
    let _ = (x, y, width, height);
    platform.never()
}

/// `CoreGraphics.CGRectOffset(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectOffset(_:_:_:)")
)]
pub fn cg_rect_offset(platform: Platform, rect: CgRect, dx: f64, dy: f64) -> CgRect {
    let _ = (rect, dx, dy);
    platform.never()
}

/// `CoreGraphics.CGRectStandardize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectStandardize(_:)")
)]
pub fn cg_rect_standardize(platform: Platform, rect: CgRect) -> CgRect {
    let _ = rect;
    platform.never()
}

/// `CoreGraphics.CGRectUnion(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectUnion(_:_:)")
)]
pub fn cg_rect_union(platform: Platform, r_1: CgRect, r_2: CgRect) -> CgRect {
    let _ = (r_1, r_2);
    platform.never()
}

/// `CoreGraphics.CGSizeEqualToSize(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGSizeEqualToSize(_:_:)")
)]
pub fn cg_size_equal_to_size(platform: Platform, size_1: CgSize, size_2: CgSize) -> bool {
    let _ = (size_1, size_2);
    platform.never()
}

/// `CoreGraphics.CGSizeMake(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGSizeMake(_:_:)")
)]
pub fn cg_size_make(platform: Platform, width: f64, height: f64) -> CgSize {
    let _ = (width, height);
    platform.never()
}

/// `CoreGraphics.CGVectorMake(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGVectorMake(_:_:)")
)]
pub fn cg_vector_make(platform: Platform, dx: f64, dy: f64) -> CgVector {
    let _ = (dx, dy);
    platform.never()
}

/// `CoreGraphics.CGReleaseDisplayFadeReservation(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGReleaseDisplayFadeReservation(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_release_display_fade_reservation(platform: Platform, token: u32) -> CgError {
    let _ = token;
    platform.never()
}

/// `CoreGraphics.CGPreflightScreenCaptureAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGPreflightScreenCaptureAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_preflight_screen_capture_access(platform: Platform) -> bool {
    platform.never()
}
