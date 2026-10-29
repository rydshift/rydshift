// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.accessibilityFont`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityFont", module = "AppKit")
    )]
    pub fn accessibility_font(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityForegroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityForegroundColor", module = "AppKit")
    )]
    pub fn accessibility_foreground_color(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityBackgroundColor", module = "AppKit")
    )]
    pub fn accessibility_background_color(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityUnderlineColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityUnderlineColor", module = "AppKit")
    )]
    pub fn accessibility_underline_color(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityStrikethroughColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilityStrikethroughColor",
            module = "AppKit"
        )
    )]
    pub fn accessibility_strikethrough_color(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityUnderline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityUnderline", module = "AppKit")
    )]
    pub fn accessibility_underline(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilitySuperscript`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilitySuperscript", module = "AppKit")
    )]
    pub fn accessibility_superscript(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityStrikethrough`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityStrikethrough", module = "AppKit")
    )]
    pub fn accessibility_strikethrough(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityShadow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityShadow", module = "AppKit")
    )]
    pub fn accessibility_shadow(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityAttachment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityAttachment", module = "AppKit")
    )]
    pub fn accessibility_attachment(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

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
