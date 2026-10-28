// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, a_string: &str) -> bool {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSString.hasPrefix(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasPrefix(_:)"))]
    pub fn has_prefix(&self, str: &str) -> bool {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.hasSuffix(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasSuffix(_:)"))]
    pub fn has_suffix(&self, str: &str) -> bool {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.commonPrefix(with:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "commonPrefix(with:options:)"))]
    pub fn common_prefix(&self, str: &str, mask: NsStringCompareOptions) -> String {
        let _ = (str, mask);
        match self.absent {}
    }

    /// `Foundation.NSString.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, str: &str) -> bool {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCaseInsensitiveContains(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedCaseInsensitiveContains(_:)")
    )]
    pub fn localized_case_insensitive_contains(&self, str: &str) -> bool {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedStandardContains(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedStandardContains(_:)")
    )]
    pub fn localized_standard_contains(&self, str: &str) -> bool {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedStandardRange(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "localizedStandardRange(of:)"))]
    pub fn localized_standard_range(&self, str: &str) -> NsRange {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.range(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:)"))]
    pub fn range_of(&self, search_string: &str) -> NsRange {
        let _ = search_string;
        match self.absent {}
    }

    /// `Foundation.NSString.range(of:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:options:)"))]
    pub fn range_of_options(&self, search_string: &str, mask: NsStringCompareOptions) -> NsRange {
        let _ = (search_string, mask);
        match self.absent {}
    }
}

impl NsString {
    /// `Foundation.NSString.range(of:options:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:options:range:)"))]
    pub fn range_of_options_range(
        &self,
        search_string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_search: NsRange,
    ) -> NsRange {
        let _ = (search_string, mask, range_of_receiver_to_search);
        match self.absent {}
    }

    /// `Foundation.NSString.range(of:options:range:locale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "range(of:options:range:locale:)")
    )]
    pub fn range_of_options_range_locale(
        &self,
        search_string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_search: NsRange,
        locale: Option<&Locale>,
    ) -> NsRange {
        let _ = (search_string, mask, range_of_receiver_to_search, locale);
        match self.absent {}
    }

    /// `Foundation.NSString.rangeOfCharacter(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rangeOfCharacter(from:)"))]
    pub fn range_of_character_from(&self, search_set: &CharacterSet) -> NsRange {
        let _ = search_set;
        match self.absent {}
    }

    /// `Foundation.NSString.rangeOfCharacter(from:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfCharacter(from:options:)")
    )]
    pub fn range_of_character_from_options(
        &self,
        search_set: &CharacterSet,
        mask: NsStringCompareOptions,
    ) -> NsRange {
        let _ = (search_set, mask);
        match self.absent {}
    }

    /// `Foundation.NSString.rangeOfCharacter(from:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfCharacter(from:options:range:)")
    )]
    pub fn range_of_character_from_options_range(
        &self,
        search_set: &CharacterSet,
        mask: NsStringCompareOptions,
        range_of_receiver_to_search: NsRange,
    ) -> NsRange {
        let _ = (search_set, mask, range_of_receiver_to_search);
        match self.absent {}
    }

    /// `Foundation.NSString.rangeOfComposedCharacterSequence(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfComposedCharacterSequence(at:)")
    )]
    pub fn range_of_composed_character_sequence(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSString.rangeOfComposedCharacterSequences(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfComposedCharacterSequences(for:)")
    )]
    pub fn range_of_composed_character_sequences(&self, range: NsRange) -> NsRange {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSString.appending(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appending(_:)"))]
    pub fn appending(&self, a_string: &str) -> String {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSString.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSString.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue"))]
    pub fn float_value(&self) -> f32 {
        match self.absent {}
    }
}
