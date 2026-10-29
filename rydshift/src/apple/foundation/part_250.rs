// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.usesSignificantDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesSignificantDigits", set)
    )]
    pub fn set_uses_significant_digits(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.minimumSignificantDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSignificantDigits"))]
    pub fn minimum_significant_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimumSignificantDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumSignificantDigits", set)
    )]
    pub fn set_minimum_significant_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.maximumSignificantDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSignificantDigits"))]
    pub fn maximum_significant_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.maximumSignificantDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumSignificantDigits", set)
    )]
    pub fn set_maximum_significant_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.isPartialStringValidationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPartialStringValidationEnabled")
    )]
    pub fn is_partial_string_validation_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.isPartialStringValidationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPartialStringValidationEnabled", set)
    )]
    pub fn set_is_partial_string_validation_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.hasThousandSeparators`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasThousandSeparators", available = "macOS 15.0")
    )]
    pub fn has_thousand_separators(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.hasThousandSeparators`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasThousandSeparators", set, available = "macOS 15.0")
    )]
    pub fn set_has_thousand_separators(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.thousandSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "thousandSeparator", available = "macOS 15.0")
    )]
    pub fn thousand_separator(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.thousandSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "thousandSeparator", set, available = "macOS 15.0")
    )]
    pub fn set_thousand_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.localizesFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizesFormat", available = "macOS 15.0")
    )]
    pub fn localizes_format(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.localizesFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizesFormat", set, available = "macOS 15.0")
    )]
    pub fn set_localizes_format(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.format`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "format", available = "macOS 15.0")
    )]
    pub fn format(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.format`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "format", set, available = "macOS 15.0")
    )]
    pub fn set_format(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForZero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForZero", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_zero(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.attributedStringForZero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForZero", set, available = "macOS 15.0")
    )]
    pub fn set_attributed_string_for_zero(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForNil`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNil", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_nil(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.attributedStringForNil`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNil", set, available = "macOS 15.0")
    )]
    pub fn set_attributed_string_for_nil(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForNotANumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNotANumber", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_not_a_number(&self) -> NsAttributedString {
        match self.absent {}
    }
}
