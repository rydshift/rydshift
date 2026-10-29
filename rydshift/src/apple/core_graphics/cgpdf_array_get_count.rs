// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPDFArrayGetCount(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFArrayGetCount(_:)")
)]
pub fn cgpdf_array_get_count(platform: Platform, array: &CgpdfArrayRef) -> isize {
    let _ = array;
    platform.never()
}

/// `CoreGraphics.CGPDFArrayGetNull(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFArrayGetNull(_:_:)")
)]
pub fn cgpdf_array_get_null(platform: Platform, array: &CgpdfArrayRef, index: isize) -> bool {
    let _ = (array, index);
    platform.never()
}

/// `CoreGraphics.CGAffineTransformConcat(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGAffineTransformConcat(_:_:)")
)]
pub fn cg_affine_transform_concat(
    platform: Platform,
    t_1: CgAffineTransform,
    t_2: CgAffineTransform,
) -> CgAffineTransform {
    let _ = (t_1, t_2);
    platform.never()
}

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

/// `CoreGraphics.CGPreflightListenEventAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGPreflightListenEventAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_preflight_listen_event_access(platform: Platform) -> bool {
    platform.never()
}

/// `CoreGraphics.CGPreflightPostEventAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGPreflightPostEventAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_preflight_post_event_access(platform: Platform) -> bool {
    platform.never()
}

/// `CoreGraphics.CGRequestListenEventAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGRequestListenEventAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_request_listen_event_access(platform: Platform) -> bool {
    platform.never()
}

/// `CoreGraphics.CGRequestPostEventAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGRequestPostEventAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_request_post_event_access(platform: Platform) -> bool {
    platform.never()
}

/// `CoreGraphics.CGPDFObjectGetType(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFObjectGetType(_:)")
)]
pub fn cgpdf_object_get_type(platform: Platform, object: &CgpdfObjectRef) -> CgpdfObjectType {
    let _ = object;
    platform.never()
}
