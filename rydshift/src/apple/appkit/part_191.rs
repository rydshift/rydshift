// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontDescriptorSymbolicTraits {
    /// `AppKit.NSFontDescriptor.SymbolicTraits.italic`.
    pub const ITALIC: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(1);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.bold`.
    pub const BOLD: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(2);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.expanded`.
    pub const EXPANDED: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(32);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.condensed`.
    pub const CONDENSED: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(64);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.monoSpace`.
    pub const MONO_SPACE: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(1024);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.vertical`.
    pub const VERTICAL: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(2048);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.UIOptimized`.
    pub const UI_OPTIMIZED: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(4096);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.tightLeading`.
    pub const TIGHT_LEADING: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(32768);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.looseLeading`.
    pub const LOOSE_LEADING: NsFontDescriptorSymbolicTraits = NsFontDescriptorSymbolicTraits(65536);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classMask`.
    pub const CLASS_MASK: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(4026531840);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classOldStyleSerifs`.
    pub const CLASS_OLD_STYLE_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(268435456);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classTransitionalSerifs`.
    pub const CLASS_TRANSITIONAL_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(536870912);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classModernSerifs`.
    pub const CLASS_MODERN_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(805306368);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classClarendonSerifs`.
    pub const CLASS_CLARENDON_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(1073741824);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSlabSerifs`.
    pub const CLASS_SLAB_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(1342177280);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classFreeformSerifs`.
    pub const CLASS_FREEFORM_SERIFS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(1879048192);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSansSerif`.
    pub const CLASS_SANS_SERIF: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(2147483648);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classOrnamentals`.
    pub const CLASS_ORNAMENTALS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(2415919104);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classScripts`.
    pub const CLASS_SCRIPTS: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(2684354560);

    /// `AppKit.NSFontDescriptor.SymbolicTraits.classSymbolic`.
    pub const CLASS_SYMBOLIC: NsFontDescriptorSymbolicTraits =
        NsFontDescriptorSymbolicTraits(3221225472);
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
