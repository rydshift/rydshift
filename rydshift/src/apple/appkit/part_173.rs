// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontDescriptorAttributeName {
    /// `AppKit.NSFontDescriptor.AttributeName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsFontDescriptorAttributeName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontDescriptorAttributeName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.family`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "family"))]
    pub fn family(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.face`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "face"))]
    pub fn face(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.visibleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visibleName"))]
    pub fn visible_name(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.matrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matrix"))]
    pub fn matrix(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.variation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "variation"))]
    pub fn variation(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.characterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "characterSet"))]
    pub fn character_set(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }
}

impl NsFontDescriptorAttributeName {
    /// `AppKit.NSFontDescriptor.AttributeName.cascadeList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cascadeList"))]
    pub fn cascade_list(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.traits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traits"))]
    pub fn traits(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.fixedAdvance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fixedAdvance"))]
    pub fn fixed_advance(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.AttributeName.featureSettings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "featureSettings"))]
    pub fn feature_settings(platform: Platform) -> NsFontDescriptorAttributeName {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.FeatureKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.FeatureKey")
)]
pub struct NsFontDescriptorFeatureKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorFeatureKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontDescriptorFeatureKey {
    /// `AppKit.NSFontDescriptor.FeatureKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsFontDescriptorFeatureKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.FeatureKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontDescriptorFeatureKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.FeatureKey.typeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "typeIdentifier"))]
    pub fn type_identifier(platform: Platform) -> NsFontDescriptorFeatureKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.FeatureKey.selectorIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectorIdentifier"))]
    pub fn selector_identifier(platform: Platform) -> NsFontDescriptorFeatureKey {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.SymbolicTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.SymbolicTraits")
)]
pub struct NsFontDescriptorSymbolicTraits {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorSymbolicTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontDescriptorSymbolicTraits {
    /// `AppKit.NSFontDescriptor.SymbolicTraits.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> NsFontDescriptorSymbolicTraits {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.italic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "italic"))]
    pub fn italic(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.bold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bold"))]
    pub fn bold(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.monoSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monoSpace"))]
    pub fn mono_space(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vertical"))]
    pub fn vertical(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.UIOptimized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "UIOptimized"))]
    pub fn ui_optimized(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.tightLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tightLeading"))]
    pub fn tight_leading(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.looseLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "looseLeading"))]
    pub fn loose_leading(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }
}
