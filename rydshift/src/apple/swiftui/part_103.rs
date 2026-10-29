// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Text {
    /// `SwiftUICore.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_image(platform: Platform, image: &Image) -> Text {
        let _ = image;
        platform.never()
    }

    /// `SwiftUICore.Text.init(_:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:style:)"))]
    pub fn with_style(platform: Platform, date: &Date, style: &TextDateStyle) -> Text {
        let _ = (date, style);
        platform.never()
    }

    /// `SwiftUICore.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_date_interval(platform: Platform, interval: &DateInterval) -> Text {
        let _ = interval;
        platform.never()
    }

    /// `SwiftUICore.Text.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(
        platform: Platform,
        attributed_content: &AttributedString,
    ) -> Text {
        let _ = attributed_content;
        platform.never()
    }

    /// `SwiftUICore.Text.typesettingLanguage(_:isEnabled:)`.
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

    /// `SwiftUICore.Text.typesettingLanguage(_:isEnabled:)`.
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

    /// `SwiftUICore.Text.font(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "font(_:)"))]
    pub fn font(&self, font: Option<&Font>) -> Text {
        let _ = font;
        match self.absent {}
    }

    /// `SwiftUICore.Text.fontWeight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWeight(_:)"))]
    pub fn font_weight(&self, weight: Option<&FontWeight>) -> Text {
        let _ = weight;
        match self.absent {}
    }

    /// `SwiftUICore.Text.fontWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWidth(_:)"))]
    pub fn font_width(&self, width: Option<&FontWidth>) -> Text {
        let _ = width;
        match self.absent {}
    }

    /// `SwiftUICore.Text.bold()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold()"))]
    pub fn bold(&self) -> Text {
        match self.absent {}
    }
}

impl Text {
    /// `SwiftUICore.Text.bold(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold(_:)"))]
    pub fn bold_bool(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUICore.Text.italic()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic()"))]
    pub fn italic(&self) -> Text {
        match self.absent {}
    }

    /// `SwiftUICore.Text.italic(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic(_:)"))]
    pub fn italic_bool(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUICore.Text.monospaced(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospaced(_:)"))]
    pub fn monospaced(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUICore.Text.fontDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontDesign(_:)"))]
    pub fn font_design(&self, design: Option<FontDesign>) -> Text {
        let _ = design;
        match self.absent {}
    }

    /// `SwiftUICore.Text.monospacedDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospacedDigit()"))]
    pub fn monospaced_digit(&self) -> Text {
        match self.absent {}
    }

    /// `SwiftUICore.Text.strikethrough(_:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strikethrough(_:color:)"))]
    pub fn strikethrough_color(&self, is_active: bool, color: Option<&Color>) -> Text {
        let _ = (is_active, color);
        match self.absent {}
    }

    /// `SwiftUICore.Text.strikethrough(_:pattern:color:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "strikethrough(_:pattern:color:)")
    )]
    pub fn strikethrough_pattern_color(
        &self,
        is_active: bool,
        pattern: &TextLineStylePattern,
        color: Option<&Color>,
    ) -> Text {
        let _ = (is_active, pattern, color);
        match self.absent {}
    }

    /// `SwiftUICore.Text.underline(_:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:color:)"))]
    pub fn underline_color(&self, is_active: bool, color: Option<&Color>) -> Text {
        let _ = (is_active, color);
        match self.absent {}
    }

    /// `SwiftUICore.Text.underline(_:pattern:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:pattern:color:)"))]
    pub fn underline_pattern_color(
        &self,
        is_active: bool,
        pattern: &TextLineStylePattern,
        color: Option<&Color>,
    ) -> Text {
        let _ = (is_active, pattern, color);
        match self.absent {}
    }
}

impl Text {
    /// `SwiftUICore.Text.kerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "kerning(_:)"))]
    pub fn kerning(&self, kerning: f64) -> Text {
        let _ = kerning;
        match self.absent {}
    }

    /// `SwiftUICore.Text.tracking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tracking(_:)"))]
    pub fn tracking(&self, tracking: f64) -> Text {
        let _ = tracking;
        match self.absent {}
    }

    /// `SwiftUICore.Text.baselineOffset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baselineOffset(_:)"))]
    pub fn baseline_offset(&self, baseline_offset: f64) -> Text {
        let _ = baseline_offset;
        match self.absent {}
    }

    /// `SwiftUICore.Text.textScale(_:isEnabled:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textScale(_:isEnabled:)"))]
    pub fn text_scale(&self, scale: &TextScale, is_enabled: bool) -> Text {
        let _ = (scale, is_enabled);
        match self.absent {}
    }

    /// `SwiftUICore.Text.init(verbatim:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
    pub fn with_verbatim(platform: Platform, content: &str) -> Text {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUICore.TextAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.TextAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}
