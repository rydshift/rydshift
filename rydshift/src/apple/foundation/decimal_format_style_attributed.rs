// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Decimal.FormatStyle.Attributed`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Decimal.FormatStyle.Attributed")
)]
pub struct DecimalFormatStyleAttributed {
    pub(crate) absent: Absent,
}

impl Clone for DecimalFormatStyleAttributed {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DecimalFormatStyleAttributed {
    /// `Foundation.Decimal.FormatStyle.Attributed.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Decimal) -> AttributedString {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Attributed.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> DecimalFormatStyleAttributed {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Attributed.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Decimal.FormatStyle.Currency`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Decimal.FormatStyle.Currency")
)]
pub struct DecimalFormatStyleCurrency {
    pub(crate) absent: Absent,
}

impl Clone for DecimalFormatStyleCurrency {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DecimalFormatStyleCurrency {
    /// `Foundation.Decimal.FormatStyle.Currency.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `Foundation.Decimal.FormatStyle.Currency.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyCode"))]
    pub fn currency_code(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Decimal.FormatStyle.Currency.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyCode", set))]
    pub fn set_currency_code(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.init(code:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(code:locale:)"))]
    pub fn with_code_locale(
        platform: Platform,
        code: &str,
        locale: &Locale,
    ) -> DecimalFormatStyleCurrency {
        let _ = (code, locale);
        platform.never()
    }

    /// `Foundation.Decimal.FormatStyle.Currency.attributed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributed"))]
    pub fn attributed(&self) -> DecimalFormatStyleAttributed {
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.grouping(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "grouping(_:)"))]
    pub fn grouping(
        &self,
        group: &NumberFormatStyleConfigurationGrouping,
    ) -> DecimalFormatStyleCurrency {
        let _ = group;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.precision(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "precision(_:)"))]
    pub fn precision(
        &self,
        p: &NumberFormatStyleConfigurationPrecision,
    ) -> DecimalFormatStyleCurrency {
        let _ = p;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.sign(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sign(strategy:)"))]
    pub fn sign(
        &self,
        strategy: &CurrencyFormatStyleConfigurationSignDisplayStrategy,
    ) -> DecimalFormatStyleCurrency {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.decimalSeparator(strategy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decimalSeparator(strategy:)"))]
    pub fn decimal_separator(
        &self,
        strategy: &NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy,
    ) -> DecimalFormatStyleCurrency {
        let _ = strategy;
        match self.absent {}
    }
}

impl DecimalFormatStyleCurrency {
    /// `Foundation.Decimal.FormatStyle.Currency.scale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale(_:)"))]
    pub fn scale(&self, multiplicand: f64) -> DecimalFormatStyleCurrency {
        let _ = multiplicand;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.presentation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentation(_:)"))]
    pub fn presentation(
        &self,
        p: &CurrencyFormatStyleConfigurationPresentation,
    ) -> DecimalFormatStyleCurrency {
        let _ = p;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.notation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "notation(_:)"))]
    pub fn notation(
        &self,
        notation: &NumberFormatStyleConfigurationNotation,
    ) -> DecimalFormatStyleCurrency {
        let _ = notation;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Decimal) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale_locale(&self, locale: &Locale) -> DecimalFormatStyleCurrency {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.Decimal.FormatStyle.Currency.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Decimal.FormatStyle.Percent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Decimal.FormatStyle.Percent")
)]
pub struct DecimalFormatStylePercent {
    pub(crate) absent: Absent,
}

impl Clone for DecimalFormatStylePercent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
