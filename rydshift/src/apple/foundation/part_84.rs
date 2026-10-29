// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.negativeSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeSuffix", set))]
    pub fn set_negative_suffix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyCode"))]
    pub fn currency_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.currencyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencyCode", set))]
    pub fn set_currency_code(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.currencySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencySymbol"))]
    pub fn currency_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.currencySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currencySymbol", set))]
    pub fn set_currency_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.internationalCurrencySymbol`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "internationalCurrencySymbol")
    )]
    pub fn international_currency_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.internationalCurrencySymbol`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "internationalCurrencySymbol", set)
    )]
    pub fn set_international_currency_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.percentSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentSymbol"))]
    pub fn percent_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.percentSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentSymbol", set))]
    pub fn set_percent_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.perMillSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "perMillSymbol"))]
    pub fn per_mill_symbol(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.perMillSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "perMillSymbol", set))]
    pub fn set_per_mill_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.minusSign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minusSign"))]
    pub fn minus_sign(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minusSign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minusSign", set))]
    pub fn set_minus_sign(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.plusSign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "plusSign"))]
    pub fn plus_sign(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.plusSign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "plusSign", set))]
    pub fn set_plus_sign(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.exponentSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exponentSymbol"))]
    pub fn exponent_symbol(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.exponentSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exponentSymbol", set))]
    pub fn set_exponent_symbol(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.groupingSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSize"))]
    pub fn grouping_size(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.groupingSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingSize", set))]
    pub fn set_grouping_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.secondaryGroupingSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryGroupingSize"))]
    pub fn secondary_grouping_size(&self) -> isize {
        match self.absent {}
    }
}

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
