// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGColorSpaceCreateCopyWithStandardRange(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateCopyWithStandardRange(_:)")
)]
pub fn cg_color_space_create_copy_with_standard_range(
    platform: Platform,
    space: &CgColorSpace,
) -> CgColorSpace {
    let _ = space;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateDeviceCMYK()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateDeviceCMYK()")
)]
pub fn cg_color_space_create_device_cmyk(platform: Platform) -> CgColorSpace {
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateDeviceGray()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateDeviceGray()")
)]
pub fn cg_color_space_create_device_gray(platform: Platform) -> CgColorSpace {
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateDeviceRGB()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateDeviceRGB()")
)]
pub fn cg_color_space_create_device_rgb(platform: Platform) -> CgColorSpace {
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateExtended(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateExtended(_:)")
)]
pub fn cg_color_space_create_extended(
    platform: Platform,
    space: &CgColorSpace,
) -> Option<CgColorSpace> {
    let _ = space;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateExtendedLinearized(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateExtendedLinearized(_:)")
)]
pub fn cg_color_space_create_extended_linearized(
    platform: Platform,
    space: &CgColorSpace,
) -> Option<CgColorSpace> {
    let _ = space;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCreateLinearized(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCreateLinearized(_:)")
)]
pub fn cg_color_space_create_linearized(
    platform: Platform,
    space: &CgColorSpace,
) -> Option<CgColorSpace> {
    let _ = space;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceIsHLGBased(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceIsHLGBased(_:)")
)]
pub fn cg_color_space_is_hlg_based(platform: Platform, s: &CgColorSpace) -> bool {
    let _ = s;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceIsPQBased(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceIsPQBased(_:)")
)]
pub fn cg_color_space_is_pq_based(platform: Platform, s: &CgColorSpace) -> bool {
    let _ = s;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceUsesExtendedRange(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceUsesExtendedRange(_:)")
)]
pub fn cg_color_space_uses_extended_range(platform: Platform, space: &CgColorSpace) -> bool {
    let _ = space;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceUsesITUR_2100TF(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceUsesITUR_2100TF(_:)")
)]
pub fn cg_color_space_uses_itur2100_tf(platform: Platform, value: &CgColorSpace) -> bool {
    let _ = value;
    platform.never()
}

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
