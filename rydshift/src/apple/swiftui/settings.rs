// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Settings`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.Settings", available = "macOS 15.0")
)]
pub struct Settings<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for Settings<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Settings` to `SwiftUI.Scene`.
impl<Content: View> Scene for Settings<Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.content);
        main.never::<SomeScene>()
    }
}

impl<Content: View> Settings<Content> {
    /// `SwiftUI.Settings.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_content(platform: Platform, content: Content) -> Settings<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.SettingsLink`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SettingsLink", available = "macOS 15.0")
)]
pub struct SettingsLink<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for SettingsLink<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SettingsLink` to `SwiftUI.View`.
impl<Label: View> View for SettingsLink<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> SettingsLink<Label> {
    /// `SwiftUI.SettingsLink.init(label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(label:)", available = "macOS 15.0", builder = "label")
    )]
    pub fn with_label(platform: Platform, label: Label) -> SettingsLink<Label> {
        let _ = label;
        platform.never()
    }
}

/// `SwiftUI.Shader`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Shader"))]
pub struct Shader {
    pub(crate) absent: Absent,
}

impl Clone for Shader {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Shader {
    /// `SwiftUI.Shader.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "function"))]
    pub fn function(&self) -> ShaderFunction {
        match self.absent {}
    }

    /// Sets `SwiftUI.Shader.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "function", set))]
    pub fn set_function(&mut self, value: &ShaderFunction) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Shader.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments"))]
    pub fn arguments(&self) -> Vec<ShaderArgument> {
        match self.absent {}
    }

    /// Sets `SwiftUI.Shader.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments", set))]
    pub fn set_arguments(&mut self, value: &[&ShaderArgument]) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Shader.dithersColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dithersColor"))]
    pub fn dithers_color(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Shader.dithersColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dithersColor", set))]
    pub fn set_dithers_color(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Shader.init(function:arguments:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(function:arguments:)"))]
    pub fn with_function_arguments(
        platform: Platform,
        function: &ShaderFunction,
        arguments: &[&ShaderArgument],
    ) -> Shader {
        let _ = (function, arguments);
        platform.never()
    }

    /// `SwiftUI.Shader.compile(as:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compile(as:)", throws, async))]
    pub fn compile(&self, type_: &ShaderUsageType) -> Pending<Result<(), Error>> {
        let _ = type_;
        match self.absent {}
    }
}

/// `SwiftUI.Shader.Argument`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Shader.Argument"))]
pub struct ShaderArgument {
    pub(crate) absent: Absent,
}

impl Clone for ShaderArgument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
