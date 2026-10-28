// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ByteCountFormatStyle {
    /// `Foundation.ByteCountFormatStyle.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed"))]
    pub fn attributed(&self) -> ByteCountFormatStyleAttributed {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed", set))]
    pub fn set_attributed(&mut self, value: &ByteCountFormatStyleAttributed) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: i64) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> ByteCountFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.init(style:allowedUnits:spellsOutZero:includesActualByteCount:locale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(style:allowedUnits:spellsOutZero:includesActualByteCount:locale:)"
        )
    )]
    pub fn with_style_allowed_units_spells_out_zero_includes_actual_byte_count_locale(
        platform: Platform,
        style: ByteCountFormatStyleStyle,
        allowed_units: &ByteCountFormatStyleUnits,
        spells_out_zero: bool,
        includes_actual_byte_count: bool,
        locale: &Locale,
    ) -> ByteCountFormatStyle {
        let _ = (
            style,
            allowed_units,
            spells_out_zero,
            includes_actual_byte_count,
            locale,
        );
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.ByteCountFormatStyle.Attributed`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.ByteCountFormatStyle.Attributed")
)]
pub struct ByteCountFormatStyleAttributed {
    pub(crate) absent: Absent,
}

impl Clone for ByteCountFormatStyleAttributed {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ByteCountFormatStyleAttributed {
    /// `Foundation.ByteCountFormatStyle.Attributed.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> ByteCountFormatStyleStyle {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.Attributed.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: ByteCountFormatStyleStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits"))]
    pub fn allowed_units(&self) -> ByteCountFormatStyleUnits {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.Attributed.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits", set))]
    pub fn set_allowed_units(&mut self, value: &ByteCountFormatStyleUnits) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.spellsOutZero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellsOutZero"))]
    pub fn spells_out_zero(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.Attributed.spellsOutZero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spellsOutZero", set))]
    pub fn set_spells_out_zero(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.includesActualByteCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesActualByteCount"))]
    pub fn includes_actual_byte_count(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.Attributed.includesActualByteCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesActualByteCount", set)
    )]
    pub fn set_includes_actual_byte_count(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatStyle.Attributed.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }
}

impl ByteCountFormatStyleAttributed {
    /// `Foundation.ByteCountFormatStyle.Attributed.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> ByteCountFormatStyleAttributed {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: i64) -> AttributedString {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatStyle.Attributed.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.ByteCountFormatStyle.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.ByteCountFormatStyle.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ByteCountFormatStyleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "file"))]
    File,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "memory"))]
    Memory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimal"))]
    Decimal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "binary"))]
    Binary,
}

/// `Foundation.ByteCountFormatStyle.Units`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.ByteCountFormatStyle.Units")
)]
pub struct ByteCountFormatStyleUnits {
    pub(crate) absent: Absent,
}

impl Clone for ByteCountFormatStyleUnits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
