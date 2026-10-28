// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Decimal {
    /// `Foundation.Decimal.init(floatLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(floatLiteral:)"))]
    pub fn with_float_literal(platform: Platform, value: f64) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.init(integerLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integerLiteral:)"))]
    pub fn with_integer_literal(platform: Platform, value: isize) -> Decimal {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Decimal.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Decimal.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.Decimal.negate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "negate()"))]
    pub fn negate(&mut self) {
        match self.absent {}
    }

    /// `Foundation.Decimal.distance(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:)"))]
    pub fn distance(&self, other: &Decimal) -> Decimal {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Decimal.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(&self, n: &Decimal) -> Decimal {
        let _ = n;
        match self.absent {}
    }

    /// `Foundation.Decimal.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Decimal.init(_:format:lenient:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:format:lenient:)", throws)
    )]
    pub fn with_format_lenient_decimal_format_style(
        platform: Platform,
        value: &str,
        format: &DecimalFormatStyle,
        lenient: bool,
    ) -> Result<Decimal, Error> {
        let _ = (value, format, lenient);
        platform.never()
    }

    /// `Foundation.Decimal.init(_:format:lenient:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:format:lenient:)", throws)
    )]
    pub fn with_format_lenient_decimal_format_style_percent(
        platform: Platform,
        value: &str,
        format: &DecimalFormatStylePercent,
        lenient: bool,
    ) -> Result<Decimal, Error> {
        let _ = (value, format, lenient);
        platform.never()
    }
}

impl Decimal {
    /// `Foundation.Decimal.init(_:format:lenient:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:format:lenient:)", throws)
    )]
    pub fn with_format_lenient_decimal_format_style_currency(
        platform: Platform,
        value: &str,
        format: &DecimalFormatStyleCurrency,
        lenient: bool,
    ) -> Result<Decimal, Error> {
        let _ = (value, format, lenient);
        platform.never()
    }

    /// `Foundation.Decimal.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Decimal {
        platform.never()
    }
}

/// `Foundation.Decimal.FormatStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Decimal.FormatStyle")
)]
pub struct DecimalFormatStyle {
    pub(crate) absent: Absent,
}

impl Clone for DecimalFormatStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DecimalFormatStyle {
    /// `Foundation.Decimal.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Decimal.FormatStyle.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> DecimalFormatStyle {
        let _ = locale;
        platform.never()
    }

    /// `Foundation.Decimal.FormatStyle.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed"))]
    pub fn attributed(&self) -> DecimalFormatStyleAttributed {
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.grouping(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "grouping(_:)"))]
    pub fn grouping(&self, group: &NumberFormatStyleConfigurationGrouping) -> DecimalFormatStyle {
        let _ = group;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.precision(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "precision(_:)"))]
    pub fn precision(&self, p: &NumberFormatStyleConfigurationPrecision) -> DecimalFormatStyle {
        let _ = p;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.sign(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sign(strategy:)"))]
    pub fn sign(
        &self,
        strategy: &NumberFormatStyleConfigurationSignDisplayStrategy,
    ) -> DecimalFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.decimalSeparator(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decimalSeparator(strategy:)"))]
    pub fn decimal_separator(
        &self,
        strategy: &NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy,
    ) -> DecimalFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.scale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale(_:)"))]
    pub fn scale(&self, multiplicand: f64) -> DecimalFormatStyle {
        let _ = multiplicand;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.notation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "notation(_:)"))]
    pub fn notation(
        &self,
        notation: &NumberFormatStyleConfigurationNotation,
    ) -> DecimalFormatStyle {
        let _ = notation;
        match self.absent {}
    }
}

impl DecimalFormatStyle {
    /// `Foundation.Decimal.FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Decimal) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DecimalFormatStyle {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
