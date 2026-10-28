// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgDisplayMode {
    /// `CoreGraphics.CGDisplayMode.width`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "width", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn width(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.height`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "height", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn height(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.refreshRate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "refreshRate", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn refresh_rate(&self) -> f64 {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.ioFlags`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ioFlags", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn io_flags(&self) -> u32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.ioDisplayModeID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "ioDisplayModeID",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn io_display_mode_id(&self) -> i32 {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.isUsableForDesktopGUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isUsableForDesktopGUI()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_usable_for_desktop_gui(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.pixelWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pixelWidth", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn pixel_width(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGDisplayMode.pixelHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pixelHeight", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn pixel_height(&self) -> isize {
        match self.absent {}
    }
}

/// `CoreGraphics.CGDisplayStream`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGDisplayStream",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgDisplayStream {
    pub(crate) absent: Absent,
}

impl Clone for CgDisplayStream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDisplayStream {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgDisplayStream) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGDisplayStreamUpdate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGDisplayStreamUpdate",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgDisplayStreamUpdate {
    pub(crate) absent: Absent,
}

impl Clone for CgDisplayStreamUpdate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgDisplayStreamUpdate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgDisplayStreamUpdate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGError`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGError"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgError(pub i32);

impl CgError {
    /// `CoreGraphics.CGError.success`.
    pub const SUCCESS: CgError = CgError(0);

    /// `CoreGraphics.CGError.failure`.
    pub const FAILURE: CgError = CgError(1000);

    /// `CoreGraphics.CGError.illegalArgument`.
    pub const ILLEGAL_ARGUMENT: CgError = CgError(1001);

    /// `CoreGraphics.CGError.invalidConnection`.
    pub const INVALID_CONNECTION: CgError = CgError(1002);

    /// `CoreGraphics.CGError.invalidContext`.
    pub const INVALID_CONTEXT: CgError = CgError(1003);

    /// `CoreGraphics.CGError.cannotComplete`.
    pub const CANNOT_COMPLETE: CgError = CgError(1004);

    /// `CoreGraphics.CGError.notImplemented`.
    pub const NOT_IMPLEMENTED: CgError = CgError(1006);

    /// `CoreGraphics.CGError.rangeCheck`.
    pub const RANGE_CHECK: CgError = CgError(1007);

    /// `CoreGraphics.CGError.typeCheck`.
    pub const TYPE_CHECK: CgError = CgError(1008);

    /// `CoreGraphics.CGError.invalidOperation`.
    pub const INVALID_OPERATION: CgError = CgError(1010);

    /// `CoreGraphics.CGError.noneAvailable`.
    pub const NONE_AVAILABLE: CgError = CgError(1011);
}

/// `CoreGraphics.CGEvent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGEvent",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgEvent {
    pub(crate) absent: Absent,
}

impl Clone for CgEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgEvent {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgEvent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
