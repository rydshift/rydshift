// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontDescriptorSymbolicTraits {
    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitItalic`.
    pub const TRAIT_ITALIC: UiFontDescriptorSymbolicTraits = UiFontDescriptorSymbolicTraits(1);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitBold`.
    pub const TRAIT_BOLD: UiFontDescriptorSymbolicTraits = UiFontDescriptorSymbolicTraits(2);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitExpanded`.
    pub const TRAIT_EXPANDED: UiFontDescriptorSymbolicTraits = UiFontDescriptorSymbolicTraits(32);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitCondensed`.
    pub const TRAIT_CONDENSED: UiFontDescriptorSymbolicTraits = UiFontDescriptorSymbolicTraits(64);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitMonoSpace`.
    pub const TRAIT_MONO_SPACE: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(1024);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitVertical`.
    pub const TRAIT_VERTICAL: UiFontDescriptorSymbolicTraits = UiFontDescriptorSymbolicTraits(2048);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitUIOptimized`.
    pub const TRAIT_UI_OPTIMIZED: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(4096);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitTightLeading`.
    pub const TRAIT_TIGHT_LEADING: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(32768);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitLooseLeading`.
    pub const TRAIT_LOOSE_LEADING: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(65536);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classMask`.
    pub const CLASS_MASK: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(4026531840);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classOldStyleSerifs`.
    pub const CLASS_OLD_STYLE_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(268435456);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classTransitionalSerifs`.
    pub const CLASS_TRANSITIONAL_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(536870912);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classModernSerifs`.
    pub const CLASS_MODERN_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(805306368);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classClarendonSerifs`.
    pub const CLASS_CLARENDON_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(1073741824);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSlabSerifs`.
    pub const CLASS_SLAB_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(1342177280);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classFreeformSerifs`.
    pub const CLASS_FREEFORM_SERIFS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(1879048192);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSansSerif`.
    pub const CLASS_SANS_SERIF: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(2147483648);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classOrnamentals`.
    pub const CLASS_ORNAMENTALS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(2415919104);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classScripts`.
    pub const CLASS_SCRIPTS: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(2684354560);

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSymbolic`.
    pub const CLASS_SYMBOLIC: UiFontDescriptorSymbolicTraits =
        UiFontDescriptorSymbolicTraits(3221225472);
}

/// `UIKit.UIFontDescriptor.SystemDesign`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.SystemDesign")
)]
pub struct UiFontDescriptorSystemDesign {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorSystemDesign {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptorSystemDesign {
    /// `UIKit.UIFontDescriptor.SystemDesign.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontDescriptorSystemDesign {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SystemDesign.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UiFontDescriptorSystemDesign {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SystemDesign.rounded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rounded"))]
    pub fn rounded(platform: Platform) -> UiFontDescriptorSystemDesign {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SystemDesign.serif`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "serif"))]
    pub fn serif(platform: Platform) -> UiFontDescriptorSystemDesign {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SystemDesign.monospaced`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monospaced"))]
    pub fn monospaced(platform: Platform) -> UiFontDescriptorSystemDesign {
        platform.never()
    }
}

/// `UIKit.UIFontDescriptor.TraitKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.TraitKey")
)]
pub struct UiFontDescriptorTraitKey {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorTraitKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptorTraitKey {
    /// `UIKit.UIFontDescriptor.TraitKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontDescriptorTraitKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.TraitKey.symbolic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbolic"))]
    pub fn symbolic(platform: Platform) -> UiFontDescriptorTraitKey {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.TraitKey.weight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "weight"))]
    pub fn weight(platform: Platform) -> UiFontDescriptorTraitKey {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.TraitKey.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "width"))]
    pub fn width(platform: Platform) -> UiFontDescriptorTraitKey {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.TraitKey.slant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slant"))]
    pub fn slant(platform: Platform) -> UiFontDescriptorTraitKey {
        platform.never()
    }
}

/// `UIKit.UIFontMetrics`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFontMetrics"))]
pub struct UiFontMetrics {
    pub(crate) absent: Absent,
}

impl Clone for UiFontMetrics {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontMetrics {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFontMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFontMetrics> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFontMetrics) -> bool {
        let _ = other;
        match self.absent {}
    }
}
