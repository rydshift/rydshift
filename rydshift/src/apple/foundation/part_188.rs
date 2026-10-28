// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.abbreviatingWithTildeInPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "abbreviatingWithTildeInPath")
    )]
    pub fn abbreviating_with_tilde_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.expandingTildeInPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "expandingTildeInPath"))]
    pub fn expanding_tilde_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.standardizingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardizingPath"))]
    pub fn standardizing_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.resolvingSymlinksInPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resolvingSymlinksInPath"))]
    pub fn resolving_symlinks_in_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.strings(byAppendingPaths:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strings(byAppendingPaths:)"))]
    pub fn strings(&self, paths: &[&str]) -> Vec<String> {
        let _ = paths;
        match self.absent {}
    }

    /// `Foundation.NSString.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSString.character(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "character(at:)"))]
    pub fn character(&self, index: isize) -> u16 {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsString {
        platform.never()
    }

    /// `Foundation.NSString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsString> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSString.substring(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(from:)"))]
    pub fn substring_from(&self, from: isize) -> String {
        let _ = from;
        match self.absent {}
    }
}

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

    /// `Foundation.NSString.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, a_string: &str) -> bool {
        let _ = a_string;
        match self.absent {}
    }
}
