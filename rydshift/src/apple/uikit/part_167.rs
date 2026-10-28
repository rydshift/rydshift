// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontDescriptor {
    /// `UIKit.UIFontDescriptor.withSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSize(_:)"))]
    pub fn with_size(&self, new_point_size: f64) -> UiFontDescriptor {
        let _ = new_point_size;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withMatrix(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "withMatrix(_:)", available = "iOS 18.0")
    )]
    pub fn with_matrix(&self, matrix: CgAffineTransform) -> UiFontDescriptor {
        let _ = matrix;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withFace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFace(_:)"))]
    pub fn with_face(&self, new_face: &str) -> UiFontDescriptor {
        let _ = new_face;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withFamily(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withFamily(_:)"))]
    pub fn with_family(&self, new_family: &str) -> UiFontDescriptor {
        let _ = new_family;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withSymbolicTraits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSymbolicTraits(_:)"))]
    pub fn with_symbolic_traits(
        &self,
        symbolic_traits: &UiFontDescriptorSymbolicTraits,
    ) -> Option<UiFontDescriptor> {
        let _ = symbolic_traits;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.withDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withDesign(_:)"))]
    pub fn with_design(&self, design: &UiFontDescriptorSystemDesign) -> Option<UiFontDescriptor> {
        let _ = design;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIFontDescriptor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIFontDescriptor.AttributeName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.AttributeName")
)]
pub struct UiFontDescriptorAttributeName {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorAttributeName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptorAttributeName {
    /// `UIKit.UIFontDescriptor.AttributeName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontDescriptorAttributeName {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.family`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "family"))]
    pub fn family(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.face`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "face"))]
    pub fn face(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.visibleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visibleName"))]
    pub fn visible_name(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.matrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matrix"))]
    pub fn matrix(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.characterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "characterSet"))]
    pub fn character_set(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.cascadeList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cascadeList"))]
    pub fn cascade_list(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.traits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traits"))]
    pub fn traits(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }
}

impl UiFontDescriptorAttributeName {
    /// `UIKit.UIFontDescriptor.AttributeName.fixedAdvance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fixedAdvance"))]
    pub fn fixed_advance(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.featureSettings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "featureSettings"))]
    pub fn feature_settings(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.AttributeName.textStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textStyle"))]
    pub fn text_style(platform: Platform) -> UiFontDescriptorAttributeName {
        platform.never()
    }
}

/// `UIKit.UIFontDescriptor.FeatureKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.FeatureKey")
)]
pub struct UiFontDescriptorFeatureKey {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorFeatureKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptorFeatureKey {
    /// `UIKit.UIFontDescriptor.FeatureKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiFontDescriptorFeatureKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.FeatureKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontDescriptorFeatureKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.FeatureKey.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "type"))]
    pub fn type_(platform: Platform) -> UiFontDescriptorFeatureKey {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.FeatureKey.selector`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selector"))]
    pub fn selector(platform: Platform) -> UiFontDescriptorFeatureKey {
        platform.never()
    }
}
