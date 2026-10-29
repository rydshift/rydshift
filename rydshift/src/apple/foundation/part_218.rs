// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.integerValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "integerValue"))]
    pub fn integer_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSString.longLongValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "longLongValue"))]
    pub fn long_long_value(&self) -> i64 {
        match self.absent {}
    }

    /// `Foundation.NSString.boolValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boolValue"))]
    pub fn bool_value(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSString.uppercased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uppercased"))]
    pub fn uppercased(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.lowercased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lowercased"))]
    pub fn lowercased(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.capitalized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capitalized"))]
    pub fn capitalized(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.localizedUppercase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedUppercase"))]
    pub fn localized_uppercase(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.localizedLowercase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedLowercase"))]
    pub fn localized_lowercase(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCapitalized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedCapitalized"))]
    pub fn localized_capitalized(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.uppercased(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uppercased(with:)"))]
    pub fn uppercased_with(&self, locale: Option<&Locale>) -> String {
        let _ = locale;
        match self.absent {}
    }
}

impl NsString {
    /// `Foundation.NSString.lowercased(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lowercased(with:)"))]
    pub fn lowercased_with(&self, locale: Option<&Locale>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSString.capitalized(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "capitalized(with:)"))]
    pub fn capitalized_with(&self, locale: Option<&Locale>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSString.lineRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineRange(for:)"))]
    pub fn line_range(&self, range: NsRange) -> NsRange {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSString.paragraphRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paragraphRange(for:)"))]
    pub fn paragraph_range(&self, range: NsRange) -> NsRange {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSString.decomposedStringWithCanonicalMapping`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "decomposedStringWithCanonicalMapping")
    )]
    pub fn decomposed_string_with_canonical_mapping(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.precomposedStringWithCanonicalMapping`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "precomposedStringWithCanonicalMapping")
    )]
    pub fn precomposed_string_with_canonical_mapping(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.decomposedStringWithCompatibilityMapping`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "decomposedStringWithCompatibilityMapping")
    )]
    pub fn decomposed_string_with_compatibility_mapping(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.precomposedStringWithCompatibilityMapping`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "precomposedStringWithCompatibilityMapping")
    )]
    pub fn precomposed_string_with_compatibility_mapping(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.components(separatedBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components_separated_by_str(&self, separator: &str) -> Vec<String> {
        let _ = separator;
        match self.absent {}
    }

    /// `Foundation.NSString.components(separatedBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components_separated_by_character_set(&self, separator: &CharacterSet) -> Vec<String> {
        let _ = separator;
        match self.absent {}
    }
}
