// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DecimalFormatStylePercent {
    /// `Foundation.Decimal.FormatStyle.Percent.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Decimal.FormatStyle.Percent.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> DecimalFormatStylePercent {
        let _ = locale;
        platform.never()
    }

    /// `Foundation.Decimal.FormatStyle.Percent.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed"))]
    pub fn attributed(&self) -> DecimalFormatStyleAttributed {
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.grouping(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "grouping(_:)"))]
    pub fn grouping(
        &self,
        group: &NumberFormatStyleConfigurationGrouping,
    ) -> DecimalFormatStylePercent {
        let _ = group;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.precision(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "precision(_:)"))]
    pub fn precision(
        &self,
        p: &NumberFormatStyleConfigurationPrecision,
    ) -> DecimalFormatStylePercent {
        let _ = p;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.sign(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sign(strategy:)"))]
    pub fn sign(
        &self,
        strategy: &NumberFormatStyleConfigurationSignDisplayStrategy,
    ) -> DecimalFormatStylePercent {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.decimalSeparator(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decimalSeparator(strategy:)"))]
    pub fn decimal_separator(
        &self,
        strategy: &NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy,
    ) -> DecimalFormatStylePercent {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.scale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale(_:)"))]
    pub fn scale(&self, multiplicand: f64) -> DecimalFormatStylePercent {
        let _ = multiplicand;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.notation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "notation(_:)"))]
    pub fn notation(
        &self,
        notation: &NumberFormatStyleConfigurationNotation,
    ) -> DecimalFormatStylePercent {
        let _ = notation;
        match self.absent {}
    }
}

impl DecimalFormatStylePercent {
    /// `Foundation.Decimal.FormatStyle.Percent.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Decimal) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DecimalFormatStylePercent {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Percent.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.DescriptiveNumberFormatConfiguration.Presentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.DescriptiveNumberFormatConfiguration.Presentation"
    )
)]
pub struct DescriptiveNumberFormatConfigurationPresentation {
    pub(crate) absent: Absent,
}

impl Clone for DescriptiveNumberFormatConfigurationPresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DescriptiveNumberFormatConfigurationPresentation {
    /// `Foundation.DescriptiveNumberFormatConfiguration.Presentation.spellOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spellOut"))]
    pub fn spell_out(platform: Platform) -> DescriptiveNumberFormatConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.DescriptiveNumberFormatConfiguration.Presentation.ordinal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ordinal"))]
    pub fn ordinal(platform: Platform) -> DescriptiveNumberFormatConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.DescriptiveNumberFormatConfiguration.Presentation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Dimension`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Dimension"))]
pub struct Dimension {
    pub(crate) absent: Absent,
}

impl Clone for Dimension {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Dimension {
    /// The value as a `Foundation.Unit`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_unit(&self) -> Unit {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Dimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Dimension> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Dimension) -> bool {
        let _ = other;
        match self.absent {}
    }
}
