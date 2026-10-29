// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// The platform's own conformance of `SwiftUI.TextEditor` to `SwiftUI.View`.
impl View for TextEditor {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl TextEditor {
    /// `SwiftUI.TextEditor.init(text:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(text:)"))]
    pub fn with_text(platform: Platform, text: &Binding<SwiftString>) -> TextEditor {
        let _ = text;
        platform.never()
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

/// `SwiftUI.TextField`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TextField"))]
pub struct TextField<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for TextField<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.TextField` to `SwiftUI.View`.
impl<Label: View> View for TextField<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> TextField<Label> {
    /// `SwiftUI.TextField.init(text:prompt:axis:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(text:prompt:axis:label:)", builder = "label")
    )]
    pub fn with_text_prompt_axis_label(
        platform: Platform,
        text: &Binding<SwiftString>,
        prompt: Option<&Text>,
        axis: Axis,
        label: Label,
    ) -> TextField<Label> {
        let _ = (text, prompt, axis, label);
        platform.never()
    }

    /// `SwiftUI.TextField.init(text:prompt:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(text:prompt:label:)", builder = "label")
    )]
    pub fn with_text_prompt_label(
        platform: Platform,
        text: &Binding<SwiftString>,
        prompt: Option<&Text>,
        label: Label,
    ) -> TextField<Label> {
        let _ = (text, prompt, label);
        platform.never()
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

/// The platform's own conformance of `SwiftUI.TextFormattingCommands` to `SwiftUI.Commands`.
impl Commands for TextFormattingCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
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
