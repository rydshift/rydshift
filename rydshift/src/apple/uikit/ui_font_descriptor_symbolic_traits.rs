// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFontDescriptor.SymbolicTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFontDescriptor.SymbolicTraits")
)]
pub struct UiFontDescriptorSymbolicTraits {
    pub(crate) absent: Absent,
}

impl Clone for UiFontDescriptorSymbolicTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontDescriptorSymbolicTraits {
    /// `UIKit.UIFontDescriptor.SymbolicTraits.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> UiFontDescriptorSymbolicTraits {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitItalic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitItalic"))]
    pub fn trait_italic(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitBold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitBold"))]
    pub fn trait_bold(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitExpanded"))]
    pub fn trait_expanded(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitCondensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitCondensed"))]
    pub fn trait_condensed(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitMonoSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitMonoSpace"))]
    pub fn trait_mono_space(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitVertical"))]
    pub fn trait_vertical(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitUIOptimized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitUIOptimized"))]
    pub fn trait_ui_optimized(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitTightLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitTightLeading"))]
    pub fn trait_tight_leading(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.traitLooseLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "traitLooseLeading"))]
    pub fn trait_loose_leading(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }
}

impl UiFontDescriptorSymbolicTraits {
    /// `UIKit.UIFontDescriptor.SymbolicTraits.classMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classMask"))]
    pub fn class_mask(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classOldStyleSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classOldStyleSerifs")
    )]
    pub fn class_old_style_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classTransitionalSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classTransitionalSerifs")
    )]
    pub fn class_transitional_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classModernSerifs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classModernSerifs"))]
    pub fn class_modern_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classClarendonSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classClarendonSerifs")
    )]
    pub fn class_clarendon_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSlabSerifs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSlabSerifs"))]
    pub fn class_slab_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classFreeformSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classFreeformSerifs")
    )]
    pub fn class_freeform_serifs(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSansSerif`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSansSerif"))]
    pub fn class_sans_serif(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classOrnamentals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classOrnamentals"))]
    pub fn class_ornamentals(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `UIKit.UIFontDescriptor.SymbolicTraits.classScripts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classScripts"))]
    pub fn class_scripts(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }
}

impl UiFontDescriptorSymbolicTraits {
    /// `UIKit.UIFontDescriptor.SymbolicTraits.classSymbolic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSymbolic"))]
    pub fn class_symbolic(platform: Platform) -> UiFontDescriptorSymbolicTraits {
        platform.never()
    }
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
