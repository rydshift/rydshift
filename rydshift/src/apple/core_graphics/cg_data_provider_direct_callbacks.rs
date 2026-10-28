// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGDataProviderDirectCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGDataProviderDirectCallbacks")
)]
pub struct CgDataProviderDirectCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgDataProviderDirectCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDataProviderDirectCallbacks {
    /// `CoreGraphics.CGDataProviderDirectCallbacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgDataProviderDirectCallbacks {
        platform.never()
    }

    /// `CoreGraphics.CGDataProviderDirectCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGDataProviderDirectCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version", set))]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGDataProviderSequentialCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGDataProviderSequentialCallbacks")
)]
pub struct CgDataProviderSequentialCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgDataProviderSequentialCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDataProviderSequentialCallbacks {
    /// `CoreGraphics.CGDataProviderSequentialCallbacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgDataProviderSequentialCallbacks {
        platform.never()
    }

    /// `CoreGraphics.CGDataProviderSequentialCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGDataProviderSequentialCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version", set))]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGDeviceColor`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreGraphics.CGDeviceColor"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgDeviceColor {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "red"))]
    pub red: f32,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "green"))]
    pub green: f32,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "blue"))]
    pub blue: f32,
}

impl CgDeviceColor {
    /// `CoreGraphics.CGDeviceColor.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> CgDeviceColor {
        platform.never()
    }

    /// `CoreGraphics.CGDeviceColor.init(red:green:blue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(red:green:blue:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_red_green_blue(
        platform: Platform,
        red: f32,
        green: f32,
        blue: f32,
    ) -> CgDeviceColor {
        let _ = (red, green, blue);
        platform.never()
    }
}

/// `CoreGraphics.CGDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGDisplayMode",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for CgDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDisplayMode {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgDisplayMode) -> bool {
        let _ = other;
        match self.absent {}
    }
}
