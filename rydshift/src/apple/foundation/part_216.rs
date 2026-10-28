// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsString {
    /// `Foundation.NSString.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue"))]
    pub fn int_value(&self) -> i32 {
        match self.absent {}
    }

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
}
