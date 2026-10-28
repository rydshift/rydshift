// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AttributedStringCharacterView {
    /// `Foundation.AttributedString.CharacterView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedStringCharacterView {
        platform.never()
    }

    /// `Foundation.AttributedString.CharacterView.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: &AttributedStringIndex) -> AttributedStringIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: &AttributedStringIndex) -> AttributedStringIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.index(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(_:offsetBy:)"))]
    pub fn index_offset_by(
        &self,
        i: &AttributedStringIndex,
        distance: isize,
    ) -> AttributedStringIndex {
        let _ = (i, distance);
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.index(_:offsetBy:limitedBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "index(_:offsetBy:limitedBy:)")
    )]
    pub fn index_offset_by_limited_by(
        &self,
        i: &AttributedStringIndex,
        distance: isize,
        limit: &AttributedStringIndex,
    ) -> Option<AttributedStringIndex> {
        let _ = (i, distance, limit);
        match self.absent {}
    }

    /// `Foundation.AttributedString.CharacterView.distance(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(from:to:)"))]
    pub fn distance(&self, start: &AttributedStringIndex, end: &AttributedStringIndex) -> isize {
        let _ = (start, end);
        match self.absent {}
    }
}

/// `Foundation.AttributedString.FormattingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.FormattingOptions")
)]
pub struct AttributedStringFormattingOptions {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringFormattingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringFormattingOptions {
    /// `Foundation.AttributedString.FormattingOptions.applyReplacementIndexAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applyReplacementIndexAttribute")
    )]
    pub fn apply_replacement_index_attribute(
        platform: Platform,
    ) -> AttributedStringFormattingOptions {
        platform.never()
    }
}

/// `Foundation.AttributedString.Index`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.Index")
)]
pub struct AttributedStringIndex {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.InterpolationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.InterpolationOptions")
)]
pub struct AttributedStringInterpolationOptions {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringInterpolationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringInterpolationOptions {
    /// `Foundation.AttributedString.InterpolationOptions.insertAttributesWithoutMerging`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "insertAttributesWithoutMerging")
    )]
    pub fn insert_attributes_without_merging(
        platform: Platform,
    ) -> AttributedStringInterpolationOptions {
        platform.never()
    }
}

/// `Foundation.AttributedString.LocalizationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.LocalizationOptions")
)]
pub struct AttributedStringLocalizationOptions {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringLocalizationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringLocalizationOptions {
    /// `Foundation.AttributedString.LocalizationOptions.inflect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inflect"))]
    pub fn inflect(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.LocalizationOptions.inflect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inflect", set))]
    pub fn set_inflect(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.LocalizationOptions.applyReplacementIndexAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applyReplacementIndexAttribute")
    )]
    pub fn apply_replacement_index_attribute(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.LocalizationOptions.applyReplacementIndexAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applyReplacementIndexAttribute", set)
    )]
    pub fn set_apply_replacement_index_attribute(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.LocalizationOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedStringLocalizationOptions {
        platform.never()
    }

    /// `Foundation.AttributedString.LocalizationOptions.termsOfAddressConcept(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "termsOfAddressConcept(_:)")
    )]
    pub fn terms_of_address_concept(
        platform: Platform,
        terms_of_address: &[&TermOfAddress],
    ) -> AttributedStringLocalizationOptions {
        let _ = terms_of_address;
        platform.never()
    }

    /// `Foundation.AttributedString.LocalizationOptions.localizedPhraseConcept(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedPhraseConcept(_:)")
    )]
    pub fn localized_phrase_concept(
        platform: Platform,
        phrase: &str,
    ) -> AttributedStringLocalizationOptions {
        let _ = phrase;
        platform.never()
    }
}
