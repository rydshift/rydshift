// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TapGesture {
    /// `SwiftUICore.TapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.TapGesture.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count", set))]
    pub fn set_count(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.TapGesture.init(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(count:)"))]
    pub fn with_count(platform: Platform, count: isize) -> TapGesture {
        let _ = count;
        platform.never()
    }
}

/// `SwiftUICore.Text`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Text"))]
pub struct Text {
    pub(crate) absent: Absent,
}

impl Clone for Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Text {
    /// `SwiftUICore.Text.accessibilityTextContentType(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityTextContentType(_:)", module = "SwiftUI")
    )]
    pub fn accessibility_text_content_type(&self, value: &AccessibilityTextContentType) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.accessibilityHeading(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHeading(_:)", module = "SwiftUI")
    )]
    pub fn accessibility_heading(&self, level: AccessibilityHeadingLevel) -> Text {
        let _ = level;
        match self.absent {}
    }

    /// `SwiftUICore.Text.accessibilityLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:)", module = "SwiftUI")
    )]
    pub fn accessibility_label_text(&self, label: &Text) -> Text {
        let _ = label;
        match self.absent {}
    }

    /// `SwiftUICore.Text.accessibilityLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:)", module = "SwiftUI")
    )]
    pub fn accessibility_label_localized_string_key(&self, label_key: &LocalizedStringKey) -> Text {
        let _ = label_key;
        match self.absent {}
    }

    /// `SwiftUICore.Text.accessibilityLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:)", module = "SwiftUI")
    )]
    pub fn accessibility_label_localized_string_resource(
        &self,
        label: &LocalizedStringResource,
    ) -> Text {
        let _ = label;
        match self.absent {}
    }

    /// `SwiftUICore.Text.speechAlwaysIncludesPunctuation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAlwaysIncludesPunctuation(_:)", module = "SwiftUI")
    )]
    pub fn speech_always_includes_punctuation(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.speechSpellsOutCharacters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechSpellsOutCharacters(_:)", module = "SwiftUI")
    )]
    pub fn speech_spells_out_characters(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.speechAdjustedPitch(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAdjustedPitch(_:)", module = "SwiftUI")
    )]
    pub fn speech_adjusted_pitch(&self, value: f64) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.speechAnnouncementsQueued(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAnnouncementsQueued(_:)", module = "SwiftUI")
    )]
    pub fn speech_announcements_queued(&self, value: bool) -> Text {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_resource(
        platform: Platform,
        resource: &LocalizedStringResource,
    ) -> Text {
        let _ = resource;
        platform.never()
    }
}
