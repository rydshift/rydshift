// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGFontPostScriptFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGFontPostScriptFormat")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgFontPostScriptFormat(pub i32);

impl CgFontPostScriptFormat {
    /// `CoreGraphics.CGFontPostScriptFormat.type1`.
    pub const TYPE_1: CgFontPostScriptFormat = CgFontPostScriptFormat(1);

    /// `CoreGraphics.CGFontPostScriptFormat.type3`.
    pub const TYPE_3: CgFontPostScriptFormat = CgFontPostScriptFormat(3);

    /// `CoreGraphics.CGFontPostScriptFormat.type42`.
    pub const TYPE_42: CgFontPostScriptFormat = CgFontPostScriptFormat(42);
}

/// `CoreGraphics.CGFunction`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGFunction"))]
pub struct CgFunction {
    pub(crate) absent: Absent,
}

impl Clone for CgFunction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgFunction {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgFunction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGFunctionCallbacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGFunctionCallbacks")
)]
pub struct CgFunctionCallbacks {
    pub(crate) absent: Absent,
}

impl Clone for CgFunctionCallbacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgFunctionCallbacks {
    /// `CoreGraphics.CGFunctionCallbacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgFunctionCallbacks {
        platform.never()
    }

    /// `CoreGraphics.CGFunctionCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGFunctionCallbacks.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version", set))]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGGlyphDeprecatedEnum`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGGlyphDeprecatedEnum")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgGlyphDeprecatedEnum(pub i32);

/// `CoreGraphics.CGGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGGradient"))]
pub struct CgGradient {
    pub(crate) absent: Absent,
}

impl Clone for CgGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgGradient {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgGradient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgGradient {
    /// `CoreGraphics.CGGradient.contentHeadroom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentHeadroom",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_headroom(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }
}

/// `CoreGraphics.CGGradientDrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGGradientDrawingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgGradientDrawingOptions(pub u32);

impl CgGradientDrawingOptions {
    /// `CoreGraphics.CGGradientDrawingOptions.drawsBeforeStartLocation`.
    pub const DRAWS_BEFORE_START_LOCATION: CgGradientDrawingOptions = CgGradientDrawingOptions(1);

    /// `CoreGraphics.CGGradientDrawingOptions.drawsAfterEndLocation`.
    pub const DRAWS_AFTER_END_LOCATION: CgGradientDrawingOptions = CgGradientDrawingOptions(2);
}

impl std::ops::BitOr for CgGradientDrawingOptions {
    type Output = CgGradientDrawingOptions;

    fn bitor(self, other: CgGradientDrawingOptions) -> CgGradientDrawingOptions {
        CgGradientDrawingOptions(self.0 | other.0)
    }
}

/// `CoreGraphics.CGImage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGImage"))]
pub struct CgImage {
    pub(crate) absent: Absent,
}

impl Clone for CgImage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgImage {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgImage) -> bool {
        let _ = other;
        match self.absent {}
    }
}
