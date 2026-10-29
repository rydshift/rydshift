// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSAttributedStringFormattingContextKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedStringFormattingContextKey")
)]
pub struct NsAttributedStringFormattingContextKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringFormattingContextKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringFormattingContextKey {
    /// `Foundation.NSAttributedStringFormattingContextKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringFormattingContextKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedStringFormattingContextKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringFormattingContextKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedStringFormattingContextKey.inflectionConceptsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inflectionConceptsKey")
    )]
    pub fn inflection_concepts_key(platform: Platform) -> NsAttributedStringFormattingContextKey {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.Key`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.Key")
)]
pub struct NsAttributedStringKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAttributedStringKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inlinePresentationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inlinePresentationIntent")
    )]
    pub fn inline_presentation_intent(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.alternateDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternateDescription")
    )]
    pub fn alternate_description(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.imageURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageURL"))]
    pub fn image_url(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.languageIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "languageIdentifier"))]
    pub fn language_identifier(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.markdownSourcePosition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "markdownSourcePosition")
    )]
    pub fn markdown_source_position(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.replacementIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "replacementIndex"))]
    pub fn replacement_index(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.morphology`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "morphology"))]
    pub fn morphology(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inflectionRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inflectionRule"))]
    pub fn inflection_rule(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.agreeWithArgument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "agreeWithArgument"))]
    pub fn agree_with_argument(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.agreeWithConcept`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "agreeWithConcept"))]
    pub fn agree_with_concept(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.referentConcept`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "referentConcept"))]
    pub fn referent_concept(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.inflectionAlternative`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inflectionAlternative")
    )]
    pub fn inflection_alternative(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.localizedNumberFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "localizedNumberFormat")
    )]
    pub fn localized_number_format(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.listItemDelimiter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "listItemDelimiter",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn list_item_delimiter(platform: Platform, since: Since26_0) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.presentationIntentAttributeName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presentationIntentAttributeName")
    )]
    pub fn presentation_intent_attribute_name(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

/// `Foundation.NSBackgroundActivityScheduler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSBackgroundActivityScheduler",
        available = "macOS 15.0"
    )
)]
pub struct NsBackgroundActivityScheduler {
    pub(crate) absent: Absent,
}

impl Clone for NsBackgroundActivityScheduler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBackgroundActivityScheduler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSBackgroundActivityScheduler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBackgroundActivityScheduler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBackgroundActivityScheduler) -> bool {
        let _ = other;
        match self.absent {}
    }
}
