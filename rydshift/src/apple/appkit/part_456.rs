// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextField {
    /// Sets `AppKit.NSTextField.allowsWritingTools`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsWritingTools", set, available = "macOS 15.2")
    )]
    pub fn set_allows_writing_tools(&self, since: SinceMacos15_2, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextField.allowsWritingToolsAffordance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsWritingToolsAffordance", available = "macOS 15.4")
    )]
    pub fn allows_writing_tools_affordance(&self, since: SinceMacos15_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.allowsWritingToolsAffordance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsWritingToolsAffordance",
            set,
            available = "macOS 15.4"
        )
    )]
    pub fn set_allows_writing_tools_affordance(&self, since: SinceMacos15_4, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextField.placeholderStrings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderStrings", available = "macOS 26.0")
    )]
    pub fn placeholder_strings(&self, since: SinceMacos26_0) -> Vec<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.placeholderStrings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderStrings", set, available = "macOS 26.0")
    )]
    pub fn set_placeholder_strings(&self, since: SinceMacos26_0, value: &[&str]) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextField.placeholderAttributedStrings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedStrings", available = "macOS 26.0")
    )]
    pub fn placeholder_attributed_strings(&self, since: SinceMacos26_0) -> Vec<NsAttributedString> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.placeholderAttributedStrings`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "placeholderAttributedStrings",
            set,
            available = "macOS 26.0"
        )
    )]
    pub fn set_placeholder_attributed_strings(
        &self,
        since: SinceMacos26_0,
        value: &[&NsAttributedString],
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextField.resolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resolvesNaturalAlignmentWithBaseWritingDirection",
            available = "macOS 26.0"
        )
    )]
    pub fn resolves_natural_alignment_with_base_writing_direction(
        &self,
        since: SinceMacos26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.resolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resolvesNaturalAlignmentWithBaseWritingDirection",
            set,
            available = "macOS 26.0"
        )
    )]
    pub fn set_resolves_natural_alignment_with_base_writing_direction(
        &self,
        since: SinceMacos26_0,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextField.isAutomaticTextCompletionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextCompletionEnabled")
    )]
    pub fn is_automatic_text_completion_enabled(&self) -> bool {
        match self.absent {}
    }
}

impl NsTextField {
    /// Sets `AppKit.NSTextField.isAutomaticTextCompletionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextCompletionEnabled", set)
    )]
    pub fn set_is_automatic_text_completion_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.allowsCharacterPickerTouchBarItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsCharacterPickerTouchBarItem")
    )]
    pub fn allows_character_picker_touch_bar_item(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.allowsCharacterPickerTouchBarItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsCharacterPickerTouchBarItem", set)
    )]
    pub fn set_allows_character_picker_touch_bar_item(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTextField.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTextField.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsTextField {
        let _ = attributed_string_value;
        main.never()
    }

    /// `AppKit.NSTextField.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes")
    )]
    pub fn allows_editing_text_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes", set)
    )]
    pub fn set_allows_editing_text_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }
}
