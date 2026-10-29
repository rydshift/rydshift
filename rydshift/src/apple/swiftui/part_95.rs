// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// The platform's own conformance of `SwiftUI.ProgressViewStyleConfiguration.CurrentValueLabel` to `SwiftUI.View`.
impl View for ProgressViewStyleConfigurationCurrentValueLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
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

/// The platform's own conformance of `SwiftUI.ProgressViewStyleConfiguration.Label` to `SwiftUI.View`.
impl View for ProgressViewStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ProjectionTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ProjectionTransform")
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

impl ProjectionTransform {
    /// `SwiftUI.ProjectionTransform.m11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m11"))]
    pub fn m11(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m11", set))]
    pub fn set_m11(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m12"))]
    pub fn m12(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m12", set))]
    pub fn set_m12(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m13`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m13"))]
    pub fn m13(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m13`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m13", set))]
    pub fn set_m13(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m21`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m21"))]
    pub fn m21(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m21`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m21", set))]
    pub fn set_m21(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m22`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m22"))]
    pub fn m22(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m22`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m22", set))]
    pub fn set_m22(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
