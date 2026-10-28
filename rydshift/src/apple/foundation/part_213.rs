// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsString {
    /// `Foundation.NSString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string_str(platform: Platform, a_string: &str) -> NsString {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSString.variantFittingPresentationWidth(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "variantFittingPresentationWidth(_:)")
    )]
    pub fn variant_fitting_presentation_width(&self, width: isize) -> String {
        let _ = width;
        match self.absent {}
    }

    /// `Foundation.NSString.addingPercentEncoding(withAllowedCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addingPercentEncoding(withAllowedCharacters:)")
    )]
    pub fn adding_percent_encoding(&self, allowed_characters: &CharacterSet) -> Option<String> {
        let _ = allowed_characters;
        match self.absent {}
    }

    /// `Foundation.NSString.removingPercentEncoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "removingPercentEncoding"))]
    pub fn removing_percent_encoding(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSString.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSString.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSString.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(
        platform: Platform,
        data: &[u8],
        type_identifier: &str,
    ) -> Result<NsString, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }

    /// `Foundation.NSString.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSString.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `Foundation.NSString.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSString.CompareOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.CompareOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringCompareOptions(pub usize);

impl NsStringCompareOptions {
    /// `Foundation.NSString.CompareOptions.caseInsensitive`.
    pub const CASE_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(1);

    /// `Foundation.NSString.CompareOptions.literal`.
    pub const LITERAL: NsStringCompareOptions = NsStringCompareOptions(2);

    /// `Foundation.NSString.CompareOptions.backwards`.
    pub const BACKWARDS: NsStringCompareOptions = NsStringCompareOptions(4);

    /// `Foundation.NSString.CompareOptions.anchored`.
    pub const ANCHORED: NsStringCompareOptions = NsStringCompareOptions(8);

    /// `Foundation.NSString.CompareOptions.numeric`.
    pub const NUMERIC: NsStringCompareOptions = NsStringCompareOptions(64);

    /// `Foundation.NSString.CompareOptions.diacriticInsensitive`.
    pub const DIACRITIC_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(128);

    /// `Foundation.NSString.CompareOptions.widthInsensitive`.
    pub const WIDTH_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(256);

    /// `Foundation.NSString.CompareOptions.forcedOrdering`.
    pub const FORCED_ORDERING: NsStringCompareOptions = NsStringCompareOptions(512);

    /// `Foundation.NSString.CompareOptions.regularExpression`.
    pub const REGULAR_EXPRESSION: NsStringCompareOptions = NsStringCompareOptions(1024);
}

impl std::ops::BitOr for NsStringCompareOptions {
    type Output = NsStringCompareOptions;

    fn bitor(self, other: NsStringCompareOptions) -> NsStringCompareOptions {
        NsStringCompareOptions(self.0 | other.0)
    }
}
