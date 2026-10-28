// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `CoreGraphics.CGPDFContextEndTag(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "CoreGraphics.CGPDFContextEndTag(_:)")
)]
pub fn cgpdf_context_end_tag(platform: Platform, context: &CgContext) {
    let _ = context;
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
