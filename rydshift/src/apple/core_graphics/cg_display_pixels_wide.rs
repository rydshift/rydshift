// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGDisplayPixelsWide(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayPixelsWide(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_pixels_wide(platform: Platform, display: u32) -> isize {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayRelease(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayRelease(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_release(platform: Platform, display: u32) -> CgError {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayRestoreColorSyncSettings()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayRestoreColorSyncSettings()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_restore_color_sync_settings(platform: Platform) {
    platform.never()
}

/// `CoreGraphics.CGDisplayShowCursor(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayShowCursor(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_show_cursor(platform: Platform, display: u32) -> CgError {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGMainDisplayID()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGMainDisplayID()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_main_display_id(platform: Platform) -> u32 {
    platform.never()
}

/// `CoreGraphics.CGOpenGLDisplayMaskToDisplayID(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGOpenGLDisplayMaskToDisplayID(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_open_gl_display_mask_to_display_id(platform: Platform, mask: u32) -> u32 {
    let _ = mask;
    platform.never()
}

/// `CoreGraphics.CGReleaseAllDisplays()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGReleaseAllDisplays()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_release_all_displays(platform: Platform) -> CgError {
    platform.never()
}

/// `CoreGraphics.CGShieldingWindowID(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGShieldingWindowID(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_shielding_window_id(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGShieldingWindowLevel()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGShieldingWindowLevel()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_shielding_window_level(platform: Platform) -> i32 {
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

/// `CoreGraphics.CGPDFStringGetLength(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFStringGetLength(_:)")
)]
pub fn cgpdf_string_get_length(platform: Platform, string: &CgpdfStringRef) -> isize {
    let _ = string;
    platform.never()
}

/// `CoreGraphics.CGPDFDictionaryGetCount(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFDictionaryGetCount(_:)")
)]
pub fn cgpdf_dictionary_get_count(platform: Platform, dict: &CgpdfDictionaryRef) -> isize {
    let _ = dict;
    platform.never()
}

/// `CoreGraphics.CGContextDrawConicGradient(_:_:_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGContextDrawConicGradient(_:_:_:_:)")
)]
pub fn cg_context_draw_conic_gradient(
    platform: Platform,
    c: &CgContext,
    gradient: Option<&CgGradient>,
    center: CgPoint,
    angle: f64,
) {
    let _ = (c, gradient, center, angle);
    platform.never()
}

/// `CoreGraphics.CGContextGetEDRTargetHeadroom(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGContextGetEDRTargetHeadroom(_:)")
)]
pub fn cg_context_get_edr_target_headroom(platform: Platform, c: &CgContext) -> f32 {
    let _ = c;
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

/// `CoreGraphics.CGPDFContextEndTag(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFContextEndTag(_:)")
)]
pub fn cgpdf_context_end_tag(platform: Platform, context: &CgContext) {
    let _ = context;
    platform.never()
}

/// `CoreGraphics.CGPDFContextSetIDTree(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFContextSetIDTree(_:_:)")
)]
pub fn cgpdf_context_set_id_tree(
    platform: Platform,
    context: &CgContext,
    id_tree_dictionary: &CgpdfDictionaryRef,
) {
    let _ = (context, id_tree_dictionary);
    platform.never()
}

/// `CoreGraphics.CGPDFContextSetParentTree(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFContextSetParentTree(_:_:)")
)]
pub fn cgpdf_context_set_parent_tree(
    platform: Platform,
    context: &CgContext,
    parent_tree_dictionary: &CgpdfDictionaryRef,
) {
    let _ = (context, parent_tree_dictionary);
    platform.never()
}

/// `CoreGraphics.CGPDFStreamGetDictionary(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFStreamGetDictionary(_:)")
)]
pub fn cgpdf_stream_get_dictionary(
    platform: Platform,
    stream: &CgpdfStreamRef,
) -> Option<CgpdfDictionaryRef> {
    let _ = stream;
    platform.never()
}

/// `CoreGraphics.CGColorSpaceCopyBaseColorSpace(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGColorSpaceCopyBaseColorSpace(_:)")
)]
pub fn cg_color_space_copy_base_color_space(
    platform: Platform,
    space: &CgColorSpace,
) -> CgColorSpace {
    let _ = space;
    platform.never()
}
