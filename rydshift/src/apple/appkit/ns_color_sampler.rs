// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSColorSampler`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSColorSampler"))]
pub struct NsColorSampler {
    pub(crate) absent: Absent,
}

impl Clone for NsColorSampler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsColorSampler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorSampler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorSampler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorSampler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorSampler {
    /// `AppKit.NSColorSampler.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorSampler {
        platform.never()
    }
}

/// `AppKit.NSColorSpace`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSColorSpace"))]
pub struct NsColorSpace {
    pub(crate) absent: Absent,
}

impl Clone for NsColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsColorSpace {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorSpace> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorSpace) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorSpace {
    /// `AppKit.NSColorSpace.init(iccProfileData:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(iccProfileData:)"))]
    pub fn with_icc_profile_data(platform: Platform, icc_data: &[u8]) -> Option<NsColorSpace> {
        let _ = icc_data;
        platform.never()
    }

    /// `AppKit.NSColorSpace.iccProfileData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "iccProfileData"))]
    pub fn icc_profile_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.init(cgColorSpace:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgColorSpace:)"))]
    pub fn with_cg_color_space(
        platform: Platform,
        cg_color_space: &CgColorSpace,
    ) -> Option<NsColorSpace> {
        let _ = cg_color_space;
        platform.never()
    }

    /// `AppKit.NSColorSpace.cgColorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColorSpace"))]
    pub fn cg_color_space(&self) -> Option<CgColorSpace> {
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.numberOfColorComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColorComponents"))]
    pub fn number_of_color_components(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.colorSpaceModel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpaceModel"))]
    pub fn color_space_model(&self) -> NsColorSpaceModel {
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.sRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sRGB"))]
    pub fn s_rgb(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.genericGamma22Gray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericGamma22Gray"))]
    pub fn generic_gamma22_gray(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.extendedSRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extendedSRGB"))]
    pub fn extended_srgb(platform: Platform) -> NsColorSpace {
        platform.never()
    }
}

impl NsColorSpace {
    /// `AppKit.NSColorSpace.extendedGenericGamma22Gray`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "extendedGenericGamma22Gray")
    )]
    pub fn extended_generic_gamma22_gray(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.displayP3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "displayP3"))]
    pub fn display_p3(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.adobeRGB1998`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "adobeRGB1998"))]
    pub fn adobe_rgb1998(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.genericRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericRGB"))]
    pub fn generic_rgb(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.genericGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericGray"))]
    pub fn generic_gray(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.genericCMYK`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericCMYK"))]
    pub fn generic_cmyk(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.deviceRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceRGB"))]
    pub fn device_rgb(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.deviceGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceGray"))]
    pub fn device_gray(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.deviceCMYK`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceCMYK"))]
    pub fn device_cmyk(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.availableColorSpaces(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "availableColorSpaces(with:)")
    )]
    pub fn available_color_spaces(
        platform: Platform,
        model: NsColorSpaceModel,
    ) -> Vec<NsColorSpace> {
        let _ = model;
        platform.never()
    }
}
