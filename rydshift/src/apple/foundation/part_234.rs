// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.positiveInfinitySymbol`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "positiveInfinitySymbol", set)
    )]
    pub fn set_positive_infinity_symbol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.negativeInfinitySymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeInfinitySymbol"))]
    pub fn negative_infinity_symbol(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.negativeInfinitySymbol`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "negativeInfinitySymbol", set)
    )]
    pub fn set_negative_infinity_symbol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.positivePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positivePrefix"))]
    pub fn positive_prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.positivePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positivePrefix", set))]
    pub fn set_positive_prefix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.positiveSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveSuffix"))]
    pub fn positive_suffix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.positiveSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveSuffix", set))]
    pub fn set_positive_suffix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.negativePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativePrefix"))]
    pub fn negative_prefix(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.negativePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativePrefix", set))]
    pub fn set_negative_prefix(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.negativeSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeSuffix"))]
    pub fn negative_suffix(&self) -> Option<String> {
        match self.absent {}
    }
}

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
