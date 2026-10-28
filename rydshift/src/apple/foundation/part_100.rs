// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleScript {
    /// `Foundation.Locale.Script.lao`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lao"))]
    pub fn lao(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.latin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latin"))]
    pub fn latin(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.malayalam`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "malayalam"))]
    pub fn malayalam(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.meiteiMayek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "meiteiMayek"))]
    pub fn meitei_mayek(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.myanmar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "myanmar"))]
    pub fn myanmar(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.odia`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "odia"))]
    pub fn odia(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.olChiki`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "olChiki"))]
    pub fn ol_chiki(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.sinhala`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sinhala"))]
    pub fn sinhala(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.syriac`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "syriac"))]
    pub fn syriac(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.tamil`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tamil"))]
    pub fn tamil(platform: Platform) -> LocaleScript {
        platform.never()
    }
}

impl LocaleScript {
    /// `Foundation.Locale.Script.telugu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "telugu"))]
    pub fn telugu(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.thaana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thaana"))]
    pub fn thaana(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.thai`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thai"))]
    pub fn thai(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.tibetan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tibetan"))]
    pub fn tibetan(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.isISOScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isISOScript"))]
    pub fn is_iso_script(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.Locale.Subdivision`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Subdivision")
)]
pub struct LocaleSubdivision {
    pub(crate) absent: Absent,
}

impl Clone for LocaleSubdivision {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleSubdivision {
    /// `Foundation.Locale.Subdivision.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleSubdivision {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Subdivision.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Subdivision.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Subdivision.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Subdivision.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleSubdivision {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Subdivision.subdivision(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "subdivision(for:)"))]
    pub fn subdivision(platform: Platform, region: &LocaleRegion) -> LocaleSubdivision {
        let _ = region;
        platform.never()
    }

    /// `Foundation.Locale.Subdivision.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Locale.Variant`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Variant")
)]
pub struct LocaleVariant {
    pub(crate) absent: Absent,
}

impl Clone for LocaleVariant {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
