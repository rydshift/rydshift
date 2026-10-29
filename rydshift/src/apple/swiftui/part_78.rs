// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl ProgressViewStyleConfiguration {
    /// `SwiftUI.ProgressViewStyleConfiguration.fractionCompleted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fractionCompleted"))]
    pub fn fraction_completed(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `SwiftUI.ProgressViewStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> Option<ProgressViewStyleConfigurationLabel> {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProgressViewStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&mut self, value: Option<&ProgressViewStyleConfigurationLabel>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProgressViewStyleConfiguration.currentValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentValueLabel"))]
    pub fn current_value_label(&self) -> Option<ProgressViewStyleConfigurationCurrentValueLabel> {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProgressViewStyleConfiguration.currentValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentValueLabel", set))]
    pub fn set_current_value_label(
        &mut self,
        value: Option<&ProgressViewStyleConfigurationCurrentValueLabel>,
    ) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.ProgressViewStyleConfiguration.CurrentValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ProgressViewStyleConfiguration.CurrentValueLabel")
)]
pub struct ProgressViewStyleConfigurationCurrentValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for ProgressViewStyleConfigurationCurrentValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ProgressViewStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ProgressViewStyleConfiguration.Label")
)]
pub struct ProgressViewStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ProgressViewStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.ProjectionTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ProjectionTransform")
)]
pub struct ProjectionTransform {
    pub(crate) absent: Absent,
}

impl Clone for ProjectionTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
