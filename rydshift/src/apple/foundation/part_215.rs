// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.substring(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(to:)"))]
    pub fn substring_to(&self, to: isize) -> String {
        let _ = to;
        match self.absent {}
    }

    /// `Foundation.NSString.substring(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(with:)"))]
    pub fn substring_with(&self, range: NsRange) -> String {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:)"))]
    pub fn compare_options(&self, string: &str, mask: NsStringCompareOptions) -> ComparisonResult {
        let _ = (string, mask);
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:range:)"))]
    pub fn compare_options_range(
        &self,
        string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_compare: NsRange,
    ) -> ComparisonResult {
        let _ = (string, mask, range_of_receiver_to_compare);
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:range:locale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compare(_:options:range:locale:)")
    )]
    pub fn compare_options_range_locale(
        &self,
        string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_compare: NsRange,
        locale: Option<&NsObject>,
    ) -> ComparisonResult {
        let _ = (string, mask, range_of_receiver_to_compare, locale);
        match self.absent {}
    }

    /// `Foundation.NSString.caseInsensitiveCompare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caseInsensitiveCompare(_:)"))]
    pub fn case_insensitive_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCompare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "localizedCompare(_:)"))]
    pub fn localized_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCaseInsensitiveCompare(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedCaseInsensitiveCompare(_:)")
    )]
    pub fn localized_case_insensitive_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedStandardCompare(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedStandardCompare(_:)")
    )]
    pub fn localized_standard_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }
}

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
