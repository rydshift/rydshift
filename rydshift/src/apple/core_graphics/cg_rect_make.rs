// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `CoreGraphics.CGImageCreateCopyWithContentHeadroom(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGImageCreateCopyWithContentHeadroom(_:_:)")
)]
pub fn cg_image_create_copy_with_content_headroom(
    platform: Platform,
    headroom: f32,
    image: &CgImage,
) -> Option<CgImage> {
    let _ = (headroom, image);
    platform.never()
}

/// `CoreGraphics.CGWarpMouseCursorPosition(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGWarpMouseCursorPosition(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_warp_mouse_cursor_position(platform: Platform, new_cursor_position: CgPoint) -> CgError {
    let _ = new_cursor_position;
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

/// `CoreGraphics.CGRequestScreenCaptureAccess()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGRequestScreenCaptureAccess()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_request_screen_capture_access(platform: Platform) -> bool {
    platform.never()
}

/// `CoreGraphics.CGCaptureAllDisplays()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGCaptureAllDisplays()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_capture_all_displays(platform: Platform) -> CgError {
    platform.never()
}

/// `CoreGraphics.CGDisplayBounds(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayBounds(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_bounds(platform: Platform, display: u32) -> CgRect {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayCapture(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayCapture(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_capture(platform: Platform, display: u32) -> CgError {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayCopyDisplayMode(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayCopyDisplayMode(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_copy_display_mode(platform: Platform, display: u32) -> Option<CgDisplayMode> {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayGammaTableCapacity(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayGammaTableCapacity(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_gamma_table_capacity(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayGetDrawingContext(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayGetDrawingContext(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_get_drawing_context(platform: Platform, display: u32) -> Option<CgContext> {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayHideCursor(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayHideCursor(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_hide_cursor(platform: Platform, display: u32) -> CgError {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayIDToOpenGLDisplayMask(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayIDToOpenGLDisplayMask(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_id_to_open_gl_display_mask(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayMoveCursorToPoint(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayMoveCursorToPoint(_:_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_move_cursor_to_point(
    platform: Platform,
    display: u32,
    point: CgPoint,
) -> CgError {
    let _ = (display, point);
    platform.never()
}
