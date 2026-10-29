// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Text {
    /// `SwiftUI.Text.bold(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold(_:)"))]
    pub fn bold_bool(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUI.Text.italic()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic()"))]
    pub fn italic(&self) -> Text {
        match self.absent {}
    }

    /// `SwiftUI.Text.italic(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic(_:)"))]
    pub fn italic_bool(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUI.Text.monospaced(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospaced(_:)"))]
    pub fn monospaced(&self, is_active: bool) -> Text {
        let _ = is_active;
        match self.absent {}
    }

    /// `SwiftUI.Text.fontDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontDesign(_:)"))]
    pub fn font_design(&self, design: Option<FontDesign>) -> Text {
        let _ = design;
        match self.absent {}
    }

    /// `SwiftUI.Text.monospacedDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospacedDigit()"))]
    pub fn monospaced_digit(&self) -> Text {
        match self.absent {}
    }

    /// `SwiftUI.Text.strikethrough(_:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strikethrough(_:color:)"))]
    pub fn strikethrough_color(&self, is_active: bool, color: Option<&Color>) -> Text {
        let _ = (is_active, color);
        match self.absent {}
    }

    /// `SwiftUI.Text.strikethrough(_:pattern:color:)`.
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

    /// `SwiftUI.Text.underline(_:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:color:)"))]
    pub fn underline_color(&self, is_active: bool, color: Option<&Color>) -> Text {
        let _ = (is_active, color);
        match self.absent {}
    }

    /// `SwiftUI.Text.underline(_:pattern:color:)`.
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
    /// `SwiftUI.Text.kerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "kerning(_:)"))]
    pub fn kerning(&self, kerning: f64) -> Text {
        let _ = kerning;
        match self.absent {}
    }

    /// `SwiftUI.Text.tracking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tracking(_:)"))]
    pub fn tracking(&self, tracking: f64) -> Text {
        let _ = tracking;
        match self.absent {}
    }

    /// `SwiftUI.Text.baselineOffset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baselineOffset(_:)"))]
    pub fn baseline_offset(&self, baseline_offset: f64) -> Text {
        let _ = baseline_offset;
        match self.absent {}
    }

    /// `SwiftUI.Text.textScale(_:isEnabled:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textScale(_:isEnabled:)"))]
    pub fn text_scale(&self, scale: &TextScale, is_enabled: bool) -> Text {
        let _ = (scale, is_enabled);
        match self.absent {}
    }

    /// `SwiftUI.Text.init(verbatim:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verbatim:)"))]
    pub fn with_verbatim(platform: Platform, content: &str) -> Text {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.TextAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.TextAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUI.Text.Case`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Text.Case"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextCase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "uppercase"))]
    Uppercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lowercase"))]
    Lowercase,
}

/// `SwiftUI.Text.DateStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text.DateStyle"))]
pub struct TextDateStyle {
    pub(crate) absent: Absent,
}

impl Clone for TextDateStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextDateStyle {
    /// `SwiftUI.Text.DateStyle.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "time"))]
    pub fn time(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUI.Text.DateStyle.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "date"))]
    pub fn date(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUI.Text.DateStyle.relative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "relative"))]
    pub fn relative(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUI.Text.DateStyle.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "offset"))]
    pub fn offset(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUI.Text.DateStyle.timer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "timer"))]
    pub fn timer(platform: Platform) -> TextDateStyle {
        platform.never()
    }
}

/// `SwiftUI.TextEditingCommands`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TextEditingCommands")
)]
pub struct TextEditingCommands {
    pub(crate) absent: Absent,
}

impl Clone for TextEditingCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.TextEditingCommands` to `SwiftUI.Commands`.
impl Commands for TextEditingCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

impl TextEditingCommands {
    /// `SwiftUI.TextEditingCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TextEditingCommands {
        platform.never()
    }
}
