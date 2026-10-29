// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.Text.Case`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Text.Case"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextCase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "uppercase"))]
    Uppercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lowercase"))]
    Lowercase,
}

/// `SwiftUICore.Text.DateStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.DateStyle")
)]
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
    /// `SwiftUICore.Text.DateStyle.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "time"))]
    pub fn time(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUICore.Text.DateStyle.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "date"))]
    pub fn date(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUICore.Text.DateStyle.relative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "relative"))]
    pub fn relative(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUICore.Text.DateStyle.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "offset"))]
    pub fn offset(platform: Platform) -> TextDateStyle {
        platform.never()
    }

    /// `SwiftUICore.Text.DateStyle.timer`.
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

impl TextEditingCommands {
    /// `SwiftUI.TextEditingCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TextEditingCommands {
        platform.never()
    }
}

/// `SwiftUI.TextEditor`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TextEditor"))]
pub struct TextEditor {
    pub(crate) absent: Absent,
}

impl Clone for TextEditor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.TextEditorStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TextEditorStyleConfiguration")
)]
pub struct TextEditorStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for TextEditorStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.TextFormattingCommands`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TextFormattingCommands")
)]
pub struct TextFormattingCommands {
    pub(crate) absent: Absent,
}

impl Clone for TextFormattingCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextFormattingCommands {
    /// `SwiftUI.TextFormattingCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TextFormattingCommands {
        platform.never()
    }
}

/// `SwiftUI.TextInputAutocapitalization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.TextInputAutocapitalization",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct TextInputAutocapitalization {
    pub(crate) absent: Absent,
}

impl Clone for TextInputAutocapitalization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextInputAutocapitalization {
    /// `SwiftUI.TextInputAutocapitalization.never`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "never", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn never_(platform: Platform) -> TextInputAutocapitalization {
        platform.never()
    }

    /// `SwiftUI.TextInputAutocapitalization.words`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "words", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn words(platform: Platform) -> TextInputAutocapitalization {
        platform.never()
    }

    /// `SwiftUI.TextInputAutocapitalization.sentences`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "sentences",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn sentences(platform: Platform) -> TextInputAutocapitalization {
        platform.never()
    }

    /// `SwiftUI.TextInputAutocapitalization.characters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "characters",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn characters(platform: Platform) -> TextInputAutocapitalization {
        platform.never()
    }
}

/// `SwiftUI.TextInputDictationActivation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.TextInputDictationActivation",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct TextInputDictationActivation {
    pub(crate) absent: Absent,
}

impl Clone for TextInputDictationActivation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
