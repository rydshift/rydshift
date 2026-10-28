// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontDescriptorSymbolicTraits {
    /// `AppKit.NSFontDescriptor.SymbolicTraits.classMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classMask"))]
    pub fn class_mask(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classOldStyleSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classOldStyleSerifs")
    )]
    pub fn class_old_style_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classTransitionalSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classTransitionalSerifs")
    )]
    pub fn class_transitional_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classModernSerifs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classModernSerifs"))]
    pub fn class_modern_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classClarendonSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classClarendonSerifs")
    )]
    pub fn class_clarendon_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSlabSerifs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSlabSerifs"))]
    pub fn class_slab_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classFreeformSerifs`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "classFreeformSerifs")
    )]
    pub fn class_freeform_serifs(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSansSerif`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSansSerif"))]
    pub fn class_sans_serif(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classOrnamentals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classOrnamentals"))]
    pub fn class_ornamentals(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classScripts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classScripts"))]
    pub fn class_scripts(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }
}

impl NsFontDescriptorSymbolicTraits {
    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSymbolic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "classSymbolic"))]
    pub fn class_symbolic(platform: Platform) -> NsFontDescriptorSymbolicTraits {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.SystemDesign`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.SystemDesign")
)]
pub struct NsFontDescriptorSystemDesign {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorSystemDesign {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontDescriptorSystemDesign {
    /// `AppKit.NSFontDescriptor.SystemDesign.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontDescriptorSystemDesign {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SystemDesign.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsFontDescriptorSystemDesign {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SystemDesign.serif`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "serif"))]
    pub fn serif(platform: Platform) -> NsFontDescriptorSystemDesign {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SystemDesign.monospaced`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monospaced"))]
    pub fn monospaced(platform: Platform) -> NsFontDescriptorSystemDesign {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.SystemDesign.rounded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rounded"))]
    pub fn rounded(platform: Platform) -> NsFontDescriptorSystemDesign {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.TraitKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.TraitKey")
)]
pub struct NsFontDescriptorTraitKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorTraitKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontDescriptorTraitKey {
    /// `AppKit.NSFontDescriptor.TraitKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontDescriptorTraitKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.TraitKey.symbolic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbolic"))]
    pub fn symbolic(platform: Platform) -> NsFontDescriptorTraitKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.TraitKey.weight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "weight"))]
    pub fn weight(platform: Platform) -> NsFontDescriptorTraitKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.TraitKey.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "width"))]
    pub fn width(platform: Platform) -> NsFontDescriptorTraitKey {
        platform.never()
    }

    /// `AppKit.NSFontDescriptor.TraitKey.slant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slant"))]
    pub fn slant(platform: Platform) -> NsFontDescriptorTraitKey {
        platform.never()
    }
}

/// `AppKit.NSFontDescriptor.VariationKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontDescriptor.VariationKey")
)]
pub struct NsFontDescriptorVariationKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontDescriptorVariationKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
