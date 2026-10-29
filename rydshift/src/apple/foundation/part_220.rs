// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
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

impl std::ops::BitOr for NsStringCompareOptions {
    type Output = NsStringCompareOptions;

    fn bitor(self, other: NsStringCompareOptions) -> NsStringCompareOptions {
        NsStringCompareOptions(self.0 | other.0)
    }
}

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

/// `Foundation.NSString.EncodingConversionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.EncodingConversionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringEncodingConversionOptions(pub usize);

impl std::ops::BitOr for NsStringEncodingConversionOptions {
    type Output = NsStringEncodingConversionOptions;

    fn bitor(self, other: NsStringEncodingConversionOptions) -> NsStringEncodingConversionOptions {
        NsStringEncodingConversionOptions(self.0 | other.0)
    }
}

impl NsStringEncodingConversionOptions {
    /// `Foundation.NSString.EncodingConversionOptions.allowLossy`.
    pub const ALLOW_LOSSY: NsStringEncodingConversionOptions = NsStringEncodingConversionOptions(1);

    /// `Foundation.NSString.EncodingConversionOptions.externalRepresentation`.
    pub const EXTERNAL_REPRESENTATION: NsStringEncodingConversionOptions =
        NsStringEncodingConversionOptions(2);
}

/// `Foundation.NSString.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.EnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringEnumerationOptions(pub usize);

impl std::ops::BitOr for NsStringEnumerationOptions {
    type Output = NsStringEnumerationOptions;

    fn bitor(self, other: NsStringEnumerationOptions) -> NsStringEnumerationOptions {
        NsStringEnumerationOptions(self.0 | other.0)
    }
}

impl NsStringEnumerationOptions {
    /// `Foundation.NSString.EnumerationOptions.byLines`.
    pub const BY_LINES: NsStringEnumerationOptions = NsStringEnumerationOptions(0);

    /// `Foundation.NSString.EnumerationOptions.byParagraphs`.
    pub const BY_PARAGRAPHS: NsStringEnumerationOptions = NsStringEnumerationOptions(1);

    /// `Foundation.NSString.EnumerationOptions.byComposedCharacterSequences`.
    pub const BY_COMPOSED_CHARACTER_SEQUENCES: NsStringEnumerationOptions =
        NsStringEnumerationOptions(2);

    /// `Foundation.NSString.EnumerationOptions.byWords`.
    pub const BY_WORDS: NsStringEnumerationOptions = NsStringEnumerationOptions(3);

    /// `Foundation.NSString.EnumerationOptions.bySentences`.
    pub const BY_SENTENCES: NsStringEnumerationOptions = NsStringEnumerationOptions(4);

    /// `Foundation.NSString.EnumerationOptions.byCaretPositions`.
    pub const BY_CARET_POSITIONS: NsStringEnumerationOptions = NsStringEnumerationOptions(5);

    /// `Foundation.NSString.EnumerationOptions.byDeletionClusters`.
    pub const BY_DELETION_CLUSTERS: NsStringEnumerationOptions = NsStringEnumerationOptions(6);

    /// `Foundation.NSString.EnumerationOptions.reverse`.
    pub const REVERSE: NsStringEnumerationOptions = NsStringEnumerationOptions(256);

    /// `Foundation.NSString.EnumerationOptions.substringNotRequired`.
    pub const SUBSTRING_NOT_REQUIRED: NsStringEnumerationOptions = NsStringEnumerationOptions(512);

    /// `Foundation.NSString.EnumerationOptions.localized`.
    pub const LOCALIZED: NsStringEnumerationOptions = NsStringEnumerationOptions(1024);
}

/// `Foundation.NSSwappedDouble`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSSwappedDouble"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSwappedDouble {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "v"))]
    pub v: u64,
}
