// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.secondaryGroupingSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryGroupingSize", set)
    )]
    pub fn set_secondary_grouping_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.multiplier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multiplier"))]
    pub fn multiplier(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.multiplier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multiplier", set))]
    pub fn set_multiplier(&self, value: Option<&NsNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.formatWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatWidth"))]
    pub fn format_width(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.formatWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatWidth", set))]
    pub fn set_format_width(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.paddingCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paddingCharacter"))]
    pub fn padding_character(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.paddingCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paddingCharacter", set))]
    pub fn set_padding_character(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.paddingPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paddingPosition"))]
    pub fn padding_position(&self) -> NumberFormatterPadPosition {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.paddingPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paddingPosition", set))]
    pub fn set_padding_position(&self, value: NumberFormatterPadPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.roundingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundingMode"))]
    pub fn rounding_mode(&self) -> NumberFormatterRoundingMode {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.roundingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundingMode", set))]
    pub fn set_rounding_mode(&self, value: NumberFormatterRoundingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.roundingIncrement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundingIncrement"))]
    pub fn rounding_increment(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.roundingIncrement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundingIncrement", set))]
    pub fn set_rounding_increment(&self, value: Option<&NsNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.minimumIntegerDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumIntegerDigits"))]
    pub fn minimum_integer_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimumIntegerDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumIntegerDigits", set))]
    pub fn set_minimum_integer_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.maximumIntegerDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumIntegerDigits"))]
    pub fn maximum_integer_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.maximumIntegerDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumIntegerDigits", set))]
    pub fn set_maximum_integer_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.minimumFractionDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumFractionDigits"))]
    pub fn minimum_fraction_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimumFractionDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumFractionDigits", set)
    )]
    pub fn set_minimum_fraction_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.maximumFractionDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumFractionDigits"))]
    pub fn maximum_fraction_digits(&self) -> isize {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.maximumFractionDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumFractionDigits", set)
    )]
    pub fn set_maximum_fraction_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimum"))]
    pub fn minimum(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimum", set))]
    pub fn set_minimum(&self, value: Option<&NsNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.maximum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximum"))]
    pub fn maximum(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.maximum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximum", set))]
    pub fn set_maximum(&self, value: Option<&NsNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.currencyGroupingSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyGroupingSeparator"))]
    pub fn currency_grouping_separator(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.currencyGroupingSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currencyGroupingSeparator", set)
    )]
    pub fn set_currency_grouping_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient"))]
    pub fn is_lenient(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.isLenient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLenient", set))]
    pub fn set_is_lenient(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.usesSignificantDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSignificantDigits"))]
    pub fn uses_significant_digits(&self) -> bool {
        match self.absent {}
    }
}
