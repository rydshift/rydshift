// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedString {
    /// `Foundation.NSAttributedString.textTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textTypes", module = "AppKit")
    )]
    pub fn text_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSAttributedString.textUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textUnfilteredTypes", module = "AppKit")
    )]
    pub fn text_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSAttributedString.containsAttachments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containsAttachments", module = "AppKit")
    )]
    pub fn contains_attachments(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.readableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readableTypes(for:)", module = "AppKit")
    )]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `Foundation.NSAttributedString.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "readingOptions(forType:pasteboard:)",
            module = "AppKit"
        )
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `Foundation.NSAttributedString.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)", module = "AppKit")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsAttributedString> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `Foundation.NSAttributedString.writableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writableTypes(for:)", module = "AppKit")
    )]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)", module = "AppKit")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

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
