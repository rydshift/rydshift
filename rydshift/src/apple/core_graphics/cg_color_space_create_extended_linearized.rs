// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `CoreGraphics.CGDisplayCopyColorSpace(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayCopyColorSpace(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_copy_color_space(platform: Platform, display: u32) -> CgColorSpace {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayMirrorsDisplay(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayMirrorsDisplay(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_mirrors_display(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayModelNumber(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayModelNumber(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_model_number(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayPrimaryDisplay(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayPrimaryDisplay(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_primary_display(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayRotation(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayRotation(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_rotation(platform: Platform, display: u32) -> f64 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayScreenSize(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayScreenSize(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_screen_size(platform: Platform, display: u32) -> CgSize {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplaySerialNumber(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplaySerialNumber(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_serial_number(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayUnitNumber(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayUnitNumber(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_unit_number(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGDisplayVendorNumber(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGDisplayVendorNumber(_:)",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_display_vendor_number(platform: Platform, display: u32) -> u32 {
    let _ = display;
    platform.never()
}

/// `CoreGraphics.CGRestorePermanentDisplayConfiguration()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "CoreGraphics.CGRestorePermanentDisplayConfiguration()",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub fn cg_restore_permanent_display_configuration(platform: Platform) {
    platform.never()
}
