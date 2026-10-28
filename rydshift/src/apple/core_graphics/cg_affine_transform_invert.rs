// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGAffineTransformInvert(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformInvert(_:)")
)]
pub fn cg_affine_transform_invert(platform: Platform, t: CgAffineTransform) -> CgAffineTransform {
    let _ = t;
    platform.never()
}

/// `CoreGraphics.CGAffineTransformIsIdentity(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformIsIdentity(_:)")
)]
pub fn cg_affine_transform_is_identity(platform: Platform, t: CgAffineTransform) -> bool {
    let _ = t;
    platform.never()
}

/// `CoreGraphics.CGAffineTransformMake(_:_:_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformMake(_:_:_:_:_:_:)")
)]
pub fn cg_affine_transform_make(
    platform: Platform,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
) -> CgAffineTransform {
    let _ = (a, b, c, d, tx, ty);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformMakeRotation(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformMakeRotation(_:)")
)]
pub fn cg_affine_transform_make_rotation(platform: Platform, angle: f64) -> CgAffineTransform {
    let _ = angle;
    platform.never()
}

/// `CoreGraphics.CGAffineTransformMakeScale(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformMakeScale(_:_:)")
)]
pub fn cg_affine_transform_make_scale(platform: Platform, sx: f64, sy: f64) -> CgAffineTransform {
    let _ = (sx, sy);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformMakeTranslation(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformMakeTranslation(_:_:)")
)]
pub fn cg_affine_transform_make_translation(
    platform: Platform,
    tx: f64,
    ty: f64,
) -> CgAffineTransform {
    let _ = (tx, ty);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformRotate(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformRotate(_:_:)")
)]
pub fn cg_affine_transform_rotate(
    platform: Platform,
    t: CgAffineTransform,
    angle: f64,
) -> CgAffineTransform {
    let _ = (t, angle);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformScale(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformScale(_:_:_:)")
)]
pub fn cg_affine_transform_scale(
    platform: Platform,
    t: CgAffineTransform,
    sx: f64,
    sy: f64,
) -> CgAffineTransform {
    let _ = (t, sx, sy);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformTranslate(_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformTranslate(_:_:_:)")
)]
pub fn cg_affine_transform_translate(
    platform: Platform,
    t: CgAffineTransform,
    tx: f64,
    ty: f64,
) -> CgAffineTransform {
    let _ = (t, tx, ty);
    platform.never()
}

/// `CoreGraphics.CGPointApplyAffineTransform(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPointApplyAffineTransform(_:_:)")
)]
pub fn cg_point_apply_affine_transform(
    platform: Platform,
    point: CgPoint,
    t: CgAffineTransform,
) -> CgPoint {
    let _ = (point, t);
    platform.never()
}

/// `CoreGraphics.CGRectApplyAffineTransform(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGRectApplyAffineTransform(_:_:)")
)]
pub fn cg_rect_apply_affine_transform(
    platform: Platform,
    rect: CgRect,
    t: CgAffineTransform,
) -> CgRect {
    let _ = (rect, t);
    platform.never()
}

/// `CoreGraphics.CGSizeApplyAffineTransform(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGSizeApplyAffineTransform(_:_:)")
)]
pub fn cg_size_apply_affine_transform(
    platform: Platform,
    size: CgSize,
    t: CgAffineTransform,
) -> CgSize {
    let _ = (size, t);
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
