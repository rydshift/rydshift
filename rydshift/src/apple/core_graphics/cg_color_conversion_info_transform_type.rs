// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreGraphics.CGColorConversionInfoTransformType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGColorConversionInfoTransformType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgColorConversionInfoTransformType(pub u32);

impl CgColorConversionInfoTransformType {
    /// `CoreGraphics.CGColorConversionInfoTransformType.transformFromSpace`.
    pub const TRANSFORM_FROM_SPACE: CgColorConversionInfoTransformType =
        CgColorConversionInfoTransformType(0);

    /// `CoreGraphics.CGColorConversionInfoTransformType.transformToSpace`.
    pub const TRANSFORM_TO_SPACE: CgColorConversionInfoTransformType =
        CgColorConversionInfoTransformType(1);

    /// `CoreGraphics.CGColorConversionInfoTransformType.transformApplySpace`.
    pub const TRANSFORM_APPLY_SPACE: CgColorConversionInfoTransformType =
        CgColorConversionInfoTransformType(2);
}

/// `CoreGraphics.CGColorDataFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "CoreGraphics.CGColorDataFormat")
)]
pub struct CgColorDataFormat {
    pub(crate) absent: Absent,
}

impl Clone for CgColorDataFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgColorDataFormat {
    /// `CoreGraphics.CGColorDataFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgColorDataFormat {
        platform.never()
    }

    /// `CoreGraphics.CGColorDataFormat.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version"))]
    pub fn version(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGColorDataFormat.version`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "version", set))]
    pub fn set_version(&mut self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGColorDataFormat.bitmap_info`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmap_info"))]
    pub fn bitmap_info(&self) -> CgBitmapInfo {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGColorDataFormat.bitmap_info`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmap_info", set))]
    pub fn set_bitmap_info(&mut self, value: CgBitmapInfo) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGColorDataFormat.bits_per_component`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bits_per_component"))]
    pub fn bits_per_component(&self) -> isize {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGColorDataFormat.bits_per_component`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bits_per_component", set))]
    pub fn set_bits_per_component(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGColorDataFormat.bytes_per_row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytes_per_row"))]
    pub fn bytes_per_row(&self) -> isize {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGColorDataFormat.bytes_per_row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bytes_per_row", set))]
    pub fn set_bytes_per_row(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGColorDataFormat.intent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intent"))]
    pub fn intent(&self) -> CgColorRenderingIntent {
        match self.absent {}
    }
}

impl CgColorDataFormat {
    /// Sets `CoreGraphics.CGColorDataFormat.intent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intent", set))]
    pub fn set_intent(&mut self, value: CgColorRenderingIntent) {
        let _ = value;
        match self.absent {}
    }
}

/// `CoreGraphics.CGColorModel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGColorModel", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgColorModel(pub u32);

impl CgColorModel {
    /// `CoreGraphics.CGColorModel.gray`.
    pub const GRAY: CgColorModel = CgColorModel(1);

    /// `CoreGraphics.CGColorModel.rgb`.
    pub const RGB: CgColorModel = CgColorModel(2);

    /// `CoreGraphics.CGColorModel.cmyk`.
    pub const CMYK: CgColorModel = CgColorModel(4);

    /// `CoreGraphics.CGColorModel.lab`.
    pub const LAB: CgColorModel = CgColorModel(8);

    /// `CoreGraphics.CGColorModel.deviceN`.
    pub const DEVICE_N: CgColorModel = CgColorModel(16);
}

impl std::ops::BitOr for CgColorModel {
    type Output = CgColorModel;

    fn bitor(self, other: CgColorModel) -> CgColorModel {
        CgColorModel(self.0 | other.0)
    }
}

/// `CoreGraphics.CGColorRenderingIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGColorRenderingIntent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgColorRenderingIntent(pub i32);

impl CgColorRenderingIntent {
    /// `CoreGraphics.CGColorRenderingIntent.defaultIntent`.
    pub const DEFAULT_INTENT: CgColorRenderingIntent = CgColorRenderingIntent(0);

    /// `CoreGraphics.CGColorRenderingIntent.absoluteColorimetric`.
    pub const ABSOLUTE_COLORIMETRIC: CgColorRenderingIntent = CgColorRenderingIntent(1);

    /// `CoreGraphics.CGColorRenderingIntent.relativeColorimetric`.
    pub const RELATIVE_COLORIMETRIC: CgColorRenderingIntent = CgColorRenderingIntent(2);

    /// `CoreGraphics.CGColorRenderingIntent.perceptual`.
    pub const PERCEPTUAL: CgColorRenderingIntent = CgColorRenderingIntent(3);

    /// `CoreGraphics.CGColorRenderingIntent.saturation`.
    pub const SATURATION: CgColorRenderingIntent = CgColorRenderingIntent(4);
}

/// `CoreGraphics.CGColorSpace`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGColorSpace"))]
pub struct CgColorSpace {
    pub(crate) absent: Absent,
}

impl Clone for CgColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgColorSpace {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgColorSpace) -> bool {
        let _ = other;
        match self.absent {}
    }
}
