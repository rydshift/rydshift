// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWritingToolsResultOptions {
    /// `UIKit.UIWritingToolsResultOptions.plainText`.
    pub const PLAIN_TEXT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(1);

    /// `UIKit.UIWritingToolsResultOptions.richText`.
    pub const RICH_TEXT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(2);

    /// `UIKit.UIWritingToolsResultOptions.list`.
    pub const LIST: UiWritingToolsResultOptions = UiWritingToolsResultOptions(4);

    /// `UIKit.UIWritingToolsResultOptions.table`.
    pub const TABLE: UiWritingToolsResultOptions = UiWritingToolsResultOptions(8);

    /// `UIKit.UIWritingToolsResultOptions.presentationIntent`.
    pub const PRESENTATION_INTENT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(16);
}

/// `UIKit.UIHDRHeadroomUsageLimit`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIHDRHeadroomUsageLimit"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UihdrHeadroomUsageLimit(pub isize);

impl UihdrHeadroomUsageLimit {
    /// `UIKit.UIHDRHeadroomUsageLimit.unspecified`.
    pub const UNSPECIFIED: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(-1);

    /// `UIKit.UIHDRHeadroomUsageLimit.active`.
    pub const ACTIVE: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(0);

    /// `UIKit.UIHDRHeadroomUsageLimit.inactive`.
    pub const INACTIVE: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(1);
}

/// `UIKit.UINSToolbarItemPresentationSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINSToolbarItemPresentationSize")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UinsToolbarItemPresentationSize(pub isize);

impl UinsToolbarItemPresentationSize {
    /// `UIKit.UINSToolbarItemPresentationSize.unspecified`.
    pub const UNSPECIFIED: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(-1);

    /// `UIKit.UINSToolbarItemPresentationSize.regular`.
    pub const REGULAR: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(0);

    /// `UIKit.UINSToolbarItemPresentationSize.small`.
    pub const SMALL: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(1);

    /// `UIKit.UINSToolbarItemPresentationSize.large`.
    pub const LARGE: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(3);
}

impl CgRect {
    /// `CoreFoundation.CGRect.inset(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "inset(by:)", module = "UIKit")
    )]
    pub fn inset(&self, platform: Platform, insets: UiEdgeInsets) -> CgRect {
        let _ = insets;
        platform.never()
    }
}

impl IndexPath {
    /// `Foundation.IndexPath.init(row:section:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(row:section:)", module = "UIKit")
    )]
    pub fn with_row_section(platform: Platform, row: isize, section: isize) -> IndexPath {
        let _ = (row, section);
        platform.never()
    }

    /// `Foundation.IndexPath.row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "row", module = "UIKit"))]
    pub fn row(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.IndexPath.row`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "row", set, module = "UIKit")
    )]
    pub fn set_row(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAttributedStringKey {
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

    /// `Foundation.NSAttributedString.Key.textItemTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textItemTag", module = "UIKit")
    )]
    pub fn text_item_tag(platform: Platform) -> NsAttributedStringKey {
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
