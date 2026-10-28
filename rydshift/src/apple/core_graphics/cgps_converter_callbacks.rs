// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGPSConverterCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "CoreGraphics.CGPSConverterCallbacks",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgpsConverterCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgpsConverterCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgpsConverterCallbacks {
    /// `CoreGraphics.CGPSConverterCallbacks.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> CgpsConverterCallbacks {
        platform.never()
    }

    /// `CoreGraphics.CGPSConverterCallbacks.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "version", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGPSConverterCallbacks.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "version",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.ColorSyncProfile`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "CoreGraphics.ColorSyncProfile")
)]
pub struct ColorSyncProfile {
    pub(crate) absent: Absent,
}

impl Clone for ColorSyncProfile {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColorSyncProfile {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ColorSyncProfile) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.IOSurfaceRef`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.IOSurfaceRef"))]
pub struct IoSurfaceRef {
    pub(crate) absent: Absent,
}

impl Clone for IoSurfaceRef {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IoSurfaceRef {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &IoSurfaceRef) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.acos(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.acos(_:)"))]
pub fn acos(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.asin(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.asin(_:)"))]
pub fn asin(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.atan(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.atan(_:)"))]
pub fn atan(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.cos(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.cos(_:)"))]
pub fn cos(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.sin(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.sin(_:)"))]
pub fn sin(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.tan(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.tan(_:)"))]
pub fn tan(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.acosh(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.acosh(_:)"))]
pub fn acosh(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.asinh(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.asinh(_:)"))]
pub fn asinh(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.atanh(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.atanh(_:)"))]
pub fn atanh(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}

/// `CoreGraphics.cosh(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "CoreGraphics.cosh(_:)"))]
pub fn cosh(platform: Platform, x: f64) -> f64 {
    let _ = x;
    platform.never()
}
