// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.textItemTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textItemTag", module = "UIKit")
    )]
    pub fn text_item_tag(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.writingToolsExclusionAttributeName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "writingToolsExclusionAttributeName",
            available = "iOS 18.2, macCatalyst 18.2",
            module = "UIKit"
        )
    )]
    pub fn writing_tools_exclusion_attribute_name(
        platform: Platform,
        since: SinceIos18_2Catalyst18_2,
    ) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechPunctuation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySpeechPunctuation", module = "UIKit")
    )]
    pub fn accessibility_speech_punctuation(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechLanguage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySpeechLanguage", module = "UIKit")
    )]
    pub fn accessibility_speech_language(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechPitch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySpeechPitch", module = "UIKit")
    )]
    pub fn accessibility_speech_pitch(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechQueueAnnouncement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilitySpeechQueueAnnouncement",
            module = "UIKit"
        )
    )]
    pub fn accessibility_speech_queue_announcement(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechAnnouncementPriority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilitySpeechAnnouncementPriority",
            module = "UIKit"
        )
    )]
    pub fn accessibility_speech_announcement_priority(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechIPANotation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySpeechIPANotation", module = "UIKit")
    )]
    pub fn accessibility_speech_ipa_notation(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySpeechSpellOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySpeechSpellOut", module = "UIKit")
    )]
    pub fn accessibility_speech_spell_out(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityTextHeadingLevel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityTextHeadingLevel", module = "UIKit")
    )]
    pub fn accessibility_text_heading_level(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.accessibilityTextCustom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityTextCustom", module = "UIKit")
    )]
    pub fn accessibility_text_custom(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.UIAccessibilityTextAttributeContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "UIAccessibilityTextAttributeContext",
            module = "UIKit"
        )
    )]
    pub fn ui_accessibility_text_attribute_context(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_cg_vector(&self, vector: CgVector, key: &str) {
        let _ = (vector, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_cg_affine_transform(&self, transform: CgAffineTransform, key: &str) {
        let _ = (transform, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ui_edge_insets(&self, insets: &UiEdgeInsets, key: &str) {
        let _ = (insets, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ns_directional_edge_insets(
        &self,
        insets: &NsDirectionalEdgeInsets,
        key: &str,
    ) {
        let _ = (insets, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:forKey:)", module = "UIKit")
    )]
    pub fn encode_for_key_ui_offset(&self, offset: &UiOffset, key: &str) {
        let _ = (offset, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGPoint(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGPoint(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_point(&self, key: &str) -> CgPoint {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGVector(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGVector(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_vector(&self, key: &str) -> CgVector {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGSize(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGSize(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_size(&self, key: &str) -> CgSize {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGRect(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGRect(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_rect(&self, key: &str) -> CgRect {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCGAffineTransform(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeCGAffineTransform(forKey:)", module = "UIKit")
    )]
    pub fn decode_cg_affine_transform(&self, key: &str) -> CgAffineTransform {
        let _ = key;
        match self.absent {}
    }
}
