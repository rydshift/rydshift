// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
