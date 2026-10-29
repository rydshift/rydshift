// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PresentationSizingRoot {
    /// `SwiftUI.PresentationSizingRoot.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}

/// `SwiftUI.PreviewDevice`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PreviewDevice"))]
pub struct PreviewDevice {
    pub(crate) absent: Absent,
}

impl Clone for PreviewDevice {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PreviewDevice {
    /// `SwiftUI.PreviewDevice.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUI.PreviewDevice.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> PreviewDevice {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.PreviewDevice.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, string_literal: &str) -> PreviewDevice {
        let _ = string_literal;
        platform.never()
    }
}

/// `SwiftUI.PreviewModifierContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PreviewModifierContent")
)]
pub struct PreviewModifierContent {
    pub(crate) absent: Absent,
}

impl Clone for PreviewModifierContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.PreviewModifierContent` to `SwiftUI.View`.
impl View for PreviewModifierContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.PreviewPlatform`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.PreviewPlatform"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PreviewPlatform {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "iOS"))]
    IOs,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "macOS"))]
    MacOs,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tvOS"))]
    TvOs,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "watchOS"))]
    WatchOs,
}

/// `SwiftUI.PrimitiveButtonStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PrimitiveButtonStyleConfiguration")
)]
pub struct PrimitiveButtonStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for PrimitiveButtonStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PrimitiveButtonStyleConfiguration {
    /// `SwiftUI.PrimitiveButtonStyleConfiguration.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> Option<ButtonRole> {
        match self.absent {}
    }

    /// `SwiftUI.PrimitiveButtonStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> PrimitiveButtonStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.PrimitiveButtonStyleConfiguration.trigger()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trigger()"))]
    pub fn trigger(&self) {
        match self.absent {}
    }
}

/// `SwiftUI.PrimitiveButtonStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PrimitiveButtonStyleConfiguration.Label")
)]
pub struct PrimitiveButtonStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for PrimitiveButtonStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.PrimitiveButtonStyleConfiguration.Label` to `SwiftUI.View`.
impl View for PrimitiveButtonStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ProgressView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ProgressView"))]
pub struct ProgressView<Label: View, CurrentValueLabel: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    current_value_label: PhantomData<CurrentValueLabel>,
}

impl<Label: View, CurrentValueLabel: View> Clone for ProgressView<Label, CurrentValueLabel> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.current_value_label);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ProgressView` to `SwiftUI.View`.
impl<Label: View, CurrentValueLabel: View> View for ProgressView<Label, CurrentValueLabel> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.current_value_label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ProgressViewStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ProgressViewStyleConfiguration")
)]
pub struct ProgressViewStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ProgressViewStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
