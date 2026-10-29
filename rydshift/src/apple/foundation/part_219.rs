// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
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

    /// `Foundation.NSString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string_str(platform: Platform, a_string: &str) -> NsString {
        let _ = a_string;
        platform.never()
    }
}

impl NsString {
    /// `Foundation.NSString.path(withComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "path(withComponents:)")
    )]
    pub fn path(platform: Platform, components: &[&str]) -> String {
        let _ = components;
        platform.never()
    }

    /// `Foundation.NSString.pathComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSString.isAbsolutePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAbsolutePath"))]
    pub fn is_absolute_path(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSString.lastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.deletingLastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingLastPathComponent"))]
    pub fn deleting_last_path_component(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.appendingPathComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathComponent(_:)"))]
    pub fn appending_path_component(&self, str: &str) -> String {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.pathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathExtension"))]
    pub fn path_extension(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.deletingPathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingPathExtension"))]
    pub fn deleting_path_extension(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSString.appendingPathExtension(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathExtension(_:)"))]
    pub fn appending_path_extension(&self, str: &str) -> Option<String> {
        let _ = str;
        match self.absent {}
    }

    /// `Foundation.NSString.abbreviatingWithTildeInPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "abbreviatingWithTildeInPath")
    )]
    pub fn abbreviating_with_tilde_in_path(&self) -> String {
        match self.absent {}
    }
}
