// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgColorSpace {
    /// `CoreGraphics.CGColorSpace.init(patternBaseSpace:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(patternBaseSpace:)"))]
    pub fn with_pattern_base_space(
        platform: Platform,
        base_space: Option<&CgColorSpace>,
    ) -> Option<CgColorSpace> {
        let _ = base_space;
        platform.never()
    }

    /// `CoreGraphics.CGColorSpace.numberOfComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfComponents"))]
    pub fn number_of_components(&self) -> isize {
        match self.absent {}
    }

    /// `CoreGraphics.CGColorSpace.model`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "model"))]
    pub fn model(&self) -> CgColorSpaceModel {
        match self.absent {}
    }

    /// `CoreGraphics.CGColorSpace.baseColorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseColorSpace"))]
    pub fn base_color_space(&self) -> Option<CgColorSpace> {
        match self.absent {}
    }

    /// `CoreGraphics.CGColorSpace.isWideGamutRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWideGamutRGB"))]
    pub fn is_wide_gamut_rgb(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGColorSpace.isHDR()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isHDR()"))]
    pub fn is_hdr(&self) -> bool {
        match self.absent {}
    }

    /// `CoreGraphics.CGColorSpace.supportsOutput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsOutput"))]
    pub fn supports_output(&self) -> bool {
        match self.absent {}
    }
}

/// `CoreGraphics.CGColorSpaceModel`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGColorSpaceModel"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgColorSpaceModel(pub i32);

impl CgColorSpaceModel {
    /// `CoreGraphics.CGColorSpaceModel.unknown`.
    pub const UNKNOWN: CgColorSpaceModel = CgColorSpaceModel(-1);

    /// `CoreGraphics.CGColorSpaceModel.monochrome`.
    pub const MONOCHROME: CgColorSpaceModel = CgColorSpaceModel(0);

    /// `CoreGraphics.CGColorSpaceModel.rgb`.
    pub const RGB: CgColorSpaceModel = CgColorSpaceModel(1);

    /// `CoreGraphics.CGColorSpaceModel.cmyk`.
    pub const CMYK: CgColorSpaceModel = CgColorSpaceModel(2);

    /// `CoreGraphics.CGColorSpaceModel.lab`.
    pub const LAB: CgColorSpaceModel = CgColorSpaceModel(3);

    /// `CoreGraphics.CGColorSpaceModel.deviceN`.
    pub const DEVICE_N: CgColorSpaceModel = CgColorSpaceModel(4);

    /// `CoreGraphics.CGColorSpaceModel.indexed`.
    pub const INDEXED: CgColorSpaceModel = CgColorSpaceModel(5);

    /// `CoreGraphics.CGColorSpaceModel.pattern`.
    pub const PATTERN: CgColorSpaceModel = CgColorSpaceModel(6);

    /// `CoreGraphics.CGColorSpaceModel.XYZ`.
    pub const XYZ: CgColorSpaceModel = CgColorSpaceModel(7);
}

/// `CoreGraphics.CGComponent`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGComponent"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgComponent(pub u32);

impl CgComponent {
    /// `CoreGraphics.CGComponent.unknown`.
    pub const UNKNOWN: CgComponent = CgComponent(0);

    /// `CoreGraphics.CGComponent.integer8Bit`.
    pub const INTEGER_8_BIT: CgComponent = CgComponent(1);

    /// `CoreGraphics.CGComponent.integer10Bit`.
    pub const INTEGER_10_BIT: CgComponent = CgComponent(6);

    /// `CoreGraphics.CGComponent.integer16Bit`.
    pub const INTEGER_16_BIT: CgComponent = CgComponent(2);

    /// `CoreGraphics.CGComponent.integer32Bit`.
    pub const INTEGER_32_BIT: CgComponent = CgComponent(3);

    /// `CoreGraphics.CGComponent.float16Bit`.
    pub const FLOAT_16_BIT: CgComponent = CgComponent(5);

    /// `CoreGraphics.CGComponent.float32Bit`.
    pub const FLOAT_32_BIT: CgComponent = CgComponent(4);
}

/// `CoreGraphics.CGContentInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreGraphics.CGContentInfo"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgContentInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "deepestImageComponent"))]
    pub deepest_image_component: CgComponent,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "contentColorModels"))]
    pub content_color_models: CgColorModel,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "hasWideGamut"))]
    pub has_wide_gamut: bool,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "hasTransparency"))]
    pub has_transparency: bool,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "largestContentHeadroom"))]
    pub largest_content_headroom: f32,
}

impl CgContentInfo {
    /// `CoreGraphics.CGContentInfo.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgContentInfo {
        platform.never()
    }

    /// `CoreGraphics.CGContentInfo.init(deepestImageComponent:contentColorModels:hasWideGamut:hasTransparency:largestContentHeadroom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(deepestImageComponent:contentColorModels:hasWideGamut:hasTransparency:largestContentHeadroom:)"
        )
    )]
    pub fn with_deepest_image_component_content_color_models_has_wide_gamut_has_transparency_largest_content_headroom(
        platform: Platform,
        deepest_image_component: CgComponent,
        content_color_models: CgColorModel,
        has_wide_gamut: bool,
        has_transparency: bool,
        largest_content_headroom: f32,
    ) -> CgContentInfo {
        let _ = (
            deepest_image_component,
            content_color_models,
            has_wide_gamut,
            has_transparency,
            largest_content_headroom,
        );
        platform.never()
    }
}

/// `CoreGraphics.CGContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGContext"))]
pub struct CgContext {
    pub(crate) absent: Absent,
}

impl Clone for CgContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}
