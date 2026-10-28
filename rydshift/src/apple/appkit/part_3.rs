// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityAttribute {
    /// `AppKit.NSAccessibility.Attribute.required`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "required"))]
    pub fn required(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.autoInteractableAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoInteractableAttribute")
    )]
    pub fn auto_interactable_attribute(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.dateTimeComponentsAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dateTimeComponentsAttribute")
    )]
    pub fn date_time_components_attribute(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.embeddedImageDescriptionAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "embeddedImageDescriptionAttribute")
    )]
    pub fn embedded_image_description_attribute(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.pathAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pathAttribute"))]
    pub fn path_attribute(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.textInputMarkedRangeAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textInputMarkedRangeAttribute")
    )]
    pub fn text_input_marked_range_attribute(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.blockQuoteLevelAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "blockQuoteLevelAttribute",
            available = "macOS 26.0"
        )
    )]
    pub fn block_quote_level_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.headingLevelAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "headingLevelAttribute", available = "macOS 26.0")
    )]
    pub fn heading_level_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.languageAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "languageAttribute", available = "macOS 26.0")
    )]
    pub fn language_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.visitedAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visitedAttribute", available = "macOS 26.0")
    )]
    pub fn visited_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityAttribute {
        let _ = since;
        platform.never()
    }
}

impl NsAccessibilityAttribute {
    /// `AppKit.NSAccessibility.Attribute.titleUIElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "titleUIElement"))]
    pub fn title_ui_element(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.servesAsTitleForUIElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "servesAsTitleForUIElements")
    )]
    pub fn serves_as_title_for_ui_elements(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.linkedUIElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linkedUIElements"))]
    pub fn linked_ui_elements(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.selectedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedText"))]
    pub fn selected_text(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.selectedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedTextRange"))]
    pub fn selected_text_range(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.numberOfCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numberOfCharacters"))]
    pub fn number_of_characters(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.visibleCharacterRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visibleCharacterRange")
    )]
    pub fn visible_character_range(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.sharedTextUIElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedTextUIElements")
    )]
    pub fn shared_text_ui_elements(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.sharedCharacterRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedCharacterRange")
    )]
    pub fn shared_character_range(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Attribute.insertionPointLineNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "insertionPointLineNumber")
    )]
    pub fn insertion_point_line_number(platform: Platform) -> NsAccessibilityAttribute {
        platform.never()
    }
}
