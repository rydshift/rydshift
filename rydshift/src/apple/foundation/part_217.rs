// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.uppercased(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uppercased(with:)"))]
    pub fn uppercased_with(&self, locale: Option<&Locale>) -> String {
        let _ = locale;
        match self.absent {}
    }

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
}

impl NsString {
    /// `Foundation.NSString.components(separatedBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "components(separatedBy:)"))]
    pub fn components_separated_by_character_set(&self, separator: &CharacterSet) -> Vec<String> {
        let _ = separator;
        match self.absent {}
    }

    /// `Foundation.NSString.trimmingCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trimmingCharacters(in:)"))]
    pub fn trimming_characters(&self, set: &CharacterSet) -> String {
        let _ = set;
        match self.absent {}
    }

    /// `Foundation.NSString.padding(toLength:withPad:startingAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "padding(toLength:withPad:startingAt:)")
    )]
    pub fn padding(&self, new_length: isize, pad_string: &str, pad_index: isize) -> String {
        let _ = (new_length, pad_string, pad_index);
        match self.absent {}
    }

    /// `Foundation.NSString.folding(options:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "folding(options:locale:)"))]
    pub fn folding(&self, options: NsStringCompareOptions, locale: Option<&Locale>) -> String {
        let _ = (options, locale);
        match self.absent {}
    }

    /// `Foundation.NSString.replacingOccurrences(of:with:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacingOccurrences(of:with:options:range:)")
    )]
    pub fn replacing_occurrences_of_with_options_range(
        &self,
        target: &str,
        replacement: &str,
        options: NsStringCompareOptions,
        search_range: NsRange,
    ) -> String {
        let _ = (target, replacement, options, search_range);
        match self.absent {}
    }

    /// `Foundation.NSString.replacingOccurrences(of:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacingOccurrences(of:with:)")
    )]
    pub fn replacing_occurrences_of_with(&self, target: &str, replacement: &str) -> String {
        let _ = (target, replacement);
        match self.absent {}
    }

    /// `Foundation.NSString.replacingCharacters(in:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacingCharacters(in:with:)")
    )]
    pub fn replacing_characters(&self, range: NsRange, replacement: &str) -> String {
        let _ = (range, replacement);
        match self.absent {}
    }

    /// `Foundation.NSString.applyingTransform(_:reverse:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applyingTransform(_:reverse:)")
    )]
    pub fn applying_transform(&self, transform: &StringTransform, reverse: bool) -> Option<String> {
        let _ = (transform, reverse);
        match self.absent {}
    }

    /// `Foundation.NSString.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.hash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hash"))]
    pub fn hash_(&self) -> isize {
        match self.absent {}
    }
}
