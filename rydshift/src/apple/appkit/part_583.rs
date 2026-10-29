// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.accessibilityLink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityLink", module = "AppKit")
    )]
    pub fn accessibility_link(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityAutocorrected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityAutocorrected", module = "AppKit")
    )]
    pub fn accessibility_autocorrected(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityAlignment", module = "AppKit")
    )]
    pub fn accessibility_alignment(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityFontBoldAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilityFontBoldAttribute",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn accessibility_font_bold_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityFontItalicAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilityFontItalicAttribute",
            available = "macOS 26.0",
            module = "AppKit"
        )
    )]
    pub fn accessibility_font_italic_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityListItemPrefix`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityListItemPrefix", module = "AppKit")
    )]
    pub fn accessibility_list_item_prefix(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityListItemIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityListItemIndex", module = "AppKit")
    )]
    pub fn accessibility_list_item_index(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityListItemLevel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityListItemLevel", module = "AppKit")
    )]
    pub fn accessibility_list_item_level(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityMisspelled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityMisspelled", module = "AppKit")
    )]
    pub fn accessibility_misspelled(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityMarkedMisspelled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityMarkedMisspelled", module = "AppKit")
    )]
    pub fn accessibility_marked_misspelled(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.accessibilityLanguage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityLanguage", module = "AppKit")
    )]
    pub fn accessibility_language(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityCustomText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityCustomText", module = "AppKit")
    )]
    pub fn accessibility_custom_text(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityAnnotationTextAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilityAnnotationTextAttribute",
            module = "AppKit"
        )
    )]
    pub fn accessibility_annotation_text_attribute(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.writingToolsExclusion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "writingToolsExclusion",
            available = "macOS 15.2",
            module = "AppKit"
        )
    )]
    pub fn writing_tools_exclusion(
        platform: Platform,
        since: SinceMacos15_2,
    ) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.cursor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cursor", module = "AppKit")
    )]
    pub fn cursor(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.toolTip`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toolTip", module = "AppKit")
    )]
    pub fn tool_tip(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.markedClauseSegment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "markedClauseSegment", module = "AppKit")
    )]
    pub fn marked_clause_segment(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.textAlternatives`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textAlternatives", module = "AppKit")
    )]
    pub fn text_alternatives(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.spellingState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spellingState", module = "AppKit")
    )]
    pub fn spelling_state(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.superscript`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "superscript", module = "AppKit")
    )]
    pub fn superscript(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.glyphInfo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "glyphInfo", module = "AppKit")
    )]
    pub fn glyph_info(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}
