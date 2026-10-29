// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `CoreGraphics.CGDisplayPixelsHigh(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayPixelsHigh(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_pixels_high(platform: Platform, display: u32) -> isize {
    let _ = display;
    platform.never()
}
