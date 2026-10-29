// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TitleBarWindowStyle {
    /// `SwiftUI.TitleBarWindowStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> TitleBarWindowStyle {
        platform.never()
    }
}

/// `SwiftUI.TitleOnlyLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TitleOnlyLabelStyle")
)]
pub struct TitleOnlyLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for TitleOnlyLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TitleOnlyLabelStyle {
    /// `SwiftUI.TitleOnlyLabelStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TitleOnlyLabelStyle {
        platform.never()
    }

    /// `SwiftUI.TitleOnlyLabelStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &LabelStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.Toggle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Toggle"))]
pub struct Toggle<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for Toggle<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Toggle` to `SwiftUI.View`.
impl<Label: View> View for Toggle<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> Toggle<Label> {
    /// `SwiftUI.Toggle.init(isOn:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(isOn:label:)", builder = "label")
    )]
    pub fn with_is_on_label(
        platform: Platform,
        is_on: &Binding<bool>,
        label: Label,
    ) -> Toggle<Label> {
        let _ = (is_on, label);
        platform.never()
    }
}

/// `SwiftUI.ToggleStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToggleStyleConfiguration")
)]
pub struct ToggleStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ToggleStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToggleStyleConfiguration {
    /// `SwiftUI.ToggleStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> ToggleStyleConfigurationLabel {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToggleStyleConfiguration.isOn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOn", set))]
    pub fn set_is_on(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ToggleStyleConfiguration.isMixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMixed"))]
    pub fn is_mixed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.ToggleStyleConfiguration.isMixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMixed", set))]
    pub fn set_is_mixed(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.ToggleStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToggleStyleConfiguration.Label")
)]
pub struct ToggleStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ToggleStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ToggleStyleConfiguration.Label` to `SwiftUI.View`.
impl View for ToggleStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ToolbarCommands`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarCommands"))]
pub struct ToolbarCommands {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ToolbarCommands` to `SwiftUI.Commands`.
impl Commands for ToolbarCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

impl ToolbarCommands {
    /// `SwiftUI.ToolbarCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ToolbarCommands {
        platform.never()
    }
}
