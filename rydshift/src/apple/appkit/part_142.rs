// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsColorSpace {
    /// `AppKit.NSColorSpace.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsColorSpace> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSColorSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSColorSpace.Model`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColorSpace.Model"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorSpaceModel(pub isize);

impl NsColorSpaceModel {
    /// `AppKit.NSColorSpace.Model.unknown`.
    pub const UNKNOWN: NsColorSpaceModel = NsColorSpaceModel(-1);

    /// `AppKit.NSColorSpace.Model.gray`.
    pub const GRAY: NsColorSpaceModel = NsColorSpaceModel(0);

    /// `AppKit.NSColorSpace.Model.rgb`.
    pub const RGB: NsColorSpaceModel = NsColorSpaceModel(1);

    /// `AppKit.NSColorSpace.Model.cmyk`.
    pub const CMYK: NsColorSpaceModel = NsColorSpaceModel(2);

    /// `AppKit.NSColorSpace.Model.lab`.
    pub const LAB: NsColorSpaceModel = NsColorSpaceModel(3);

    /// `AppKit.NSColorSpace.Model.deviceN`.
    pub const DEVICE_N: NsColorSpaceModel = NsColorSpaceModel(4);

    /// `AppKit.NSColorSpace.Model.indexed`.
    pub const INDEXED: NsColorSpaceModel = NsColorSpaceModel(5);

    /// `AppKit.NSColorSpace.Model.patterned`.
    pub const PATTERNED: NsColorSpaceModel = NsColorSpaceModel(6);
}

/// `AppKit.NSColorSpaceName`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSColorSpaceName"))]
pub struct NsColorSpaceName {
    pub(crate) absent: Absent,
}

impl Clone for NsColorSpaceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
