// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.numberStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle", set))]
    pub fn set_number_style(&self, value: NumberFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.generatesDecimalNumbers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "generatesDecimalNumbers"))]
    pub fn generates_decimal_numbers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.generatesDecimalNumbers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "generatesDecimalNumbers", set)
    )]
    pub fn set_generates_decimal_numbers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior"))]
    pub fn formatter_behavior(&self) -> NumberFormatterBehavior {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior", set))]
    pub fn set_formatter_behavior(&self, value: NumberFormatterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.negativeFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeFormat"))]
    pub fn negative_format(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.negativeFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeFormat", set))]
    pub fn set_negative_format(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.positiveFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveFormat"))]
    pub fn positive_format(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.positiveFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveFormat", set))]
    pub fn set_positive_format(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.allowsFloats`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFloats"))]
    pub fn allows_floats(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.allowsFloats`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFloats", set))]
    pub fn set_allows_floats(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalSeparator"))]
    pub fn decimal_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.decimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalSeparator", set))]
    pub fn set_decimal_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.alwaysShowsDecimalSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysShowsDecimalSeparator")
    )]
    pub fn always_shows_decimal_separator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.alwaysShowsDecimalSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysShowsDecimalSeparator", set)
    )]
    pub fn set_always_shows_decimal_separator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.currencyDecimalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyDecimalSeparator"))]
    pub fn currency_decimal_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.currencyDecimalSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currencyDecimalSeparator", set)
    )]
    pub fn set_currency_decimal_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.usesGroupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesGroupingSeparator"))]
    pub fn uses_grouping_separator(&self) -> bool {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.usesGroupingSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesGroupingSeparator", set)
    )]
    pub fn set_uses_grouping_separator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.groupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSeparator"))]
    pub fn grouping_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.groupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSeparator", set))]
    pub fn set_grouping_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.zeroSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zeroSymbol"))]
    pub fn zero_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.zeroSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zeroSymbol", set))]
    pub fn set_zero_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.nilSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nilSymbol"))]
    pub fn nil_symbol(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.nilSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nilSymbol", set))]
    pub fn set_nil_symbol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.notANumberSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "notANumberSymbol"))]
    pub fn not_a_number_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.notANumberSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "notANumberSymbol", set))]
    pub fn set_not_a_number_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.positiveInfinitySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveInfinitySymbol"))]
    pub fn positive_infinity_symbol(&self) -> String {
        match self.absent {}
    }
}
