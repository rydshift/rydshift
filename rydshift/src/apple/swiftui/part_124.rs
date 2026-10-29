// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TapGesture {
    /// `SwiftUI.TapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.TapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count", set))]
    pub fn set_count(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.TapGesture.init(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(count:)"))]
    pub fn with_count(platform: Platform, count: isize) -> TapGesture {
        let _ = count;
        platform.never()
    }
}

/// `SwiftUI.Text`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text"))]
pub struct Text {
    pub(crate) absent: Absent,
}

impl Clone for Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Text` to `SwiftUI.View`.
impl View for Text {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Text {
    /// `SwiftUI.Text.accessibilityTextContentType(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityTextContentType(_:)")
    )]
    pub fn accessibility_text_content_type(&self, value: &AccessibilityTextContentType) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.accessibilityHeading(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHeading(_:)"))]
    pub fn accessibility_heading(&self, level: AccessibilityHeadingLevel) -> Text {
        let _ = level;
        match self.absent {}
    }

    /// `SwiftUI.Text.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    pub fn accessibility_label_text(&self, label: &Text) -> Text {
        let _ = label;
        match self.absent {}
    }

    /// `SwiftUI.Text.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    pub fn accessibility_label_localized_string_key(&self, label_key: &LocalizedStringKey) -> Text {
        let _ = label_key;
        match self.absent {}
    }

    /// `SwiftUI.Text.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    pub fn accessibility_label_localized_string_resource(
        &self,
        label: &LocalizedStringResource,
    ) -> Text {
        let _ = label;
        match self.absent {}
    }

    /// `SwiftUI.Text.speechAlwaysIncludesPunctuation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAlwaysIncludesPunctuation(_:)")
    )]
    pub fn speech_always_includes_punctuation(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.speechSpellsOutCharacters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechSpellsOutCharacters(_:)")
    )]
    pub fn speech_spells_out_characters(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.speechAdjustedPitch(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "speechAdjustedPitch(_:)"))]
    pub fn speech_adjusted_pitch(&self, value: f64) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.speechAnnouncementsQueued(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAnnouncementsQueued(_:)")
    )]
    pub fn speech_announcements_queued(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_resource(
        platform: Platform,
        resource: &LocalizedStringResource,
    ) -> Text {
        let _ = resource;
        platform.never()
    }
}

impl Text {
    /// `SwiftUI.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_image(platform: Platform, image: &Image) -> Text {
        let _ = image;
        platform.never()
    }

    /// `SwiftUI.Text.init(_:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:style:)"))]
    pub fn with_style(platform: Platform, date: &Date, style: &TextDateStyle) -> Text {
        let _ = (date, style);
        platform.never()
    }

    /// `SwiftUI.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_date_interval(platform: Platform, interval: &DateInterval) -> Text {
        let _ = interval;
        platform.never()
    }

    /// `SwiftUI.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(
        platform: Platform,
        attributed_content: &AttributedString,
    ) -> Text {
        let _ = attributed_content;
        platform.never()
    }

    /// `SwiftUI.Text.typesettingLanguage(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "typesettingLanguage(_:isEnabled:)")
    )]
    pub fn typesetting_language_is_enabled_locale_language(
        &self,
        language: &LocaleLanguage,
        is_enabled: bool,
    ) -> Text {
        let _ = (language, is_enabled);
        match self.absent {}
    }

    /// `SwiftUI.Text.typesettingLanguage(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "typesettingLanguage(_:isEnabled:)")
    )]
    pub fn typesetting_language_is_enabled_typesetting_language(
        &self,
        language: &TypesettingLanguage,
        is_enabled: bool,
    ) -> Text {
        let _ = (language, is_enabled);
        match self.absent {}
    }

    /// `SwiftUI.Text.font(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "font(_:)"))]
    pub fn font(&self, font: Option<&Font>) -> Text {
        let _ = font;
        match self.absent {}
    }

    /// `SwiftUI.Text.fontWeight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWeight(_:)"))]
    pub fn font_weight(&self, weight: Option<&FontWeight>) -> Text {
        let _ = weight;
        match self.absent {}
    }

    /// `SwiftUI.Text.fontWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWidth(_:)"))]
    pub fn font_width(&self, width: Option<&FontWidth>) -> Text {
        let _ = width;
        match self.absent {}
    }

    /// `SwiftUI.Text.bold()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold()"))]
    pub fn bold(&self) -> Text {
        match self.absent {}
    }
}
