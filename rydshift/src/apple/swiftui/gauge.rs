// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Gauge`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Gauge"))]
pub struct Gauge<Label: View, CurrentValueLabel: View, BoundsLabel: View, MarkedValueLabels: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    current_value_label: PhantomData<CurrentValueLabel>,
    bounds_label: PhantomData<BoundsLabel>,
    marked_value_labels: PhantomData<MarkedValueLabels>,
}

impl<Label: View, CurrentValueLabel: View, BoundsLabel: View, MarkedValueLabels: View> Clone
    for Gauge<Label, CurrentValueLabel, BoundsLabel, MarkedValueLabels>
{
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (
            self.label,
            self.current_value_label,
            self.bounds_label,
            self.marked_value_labels,
        );
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Gauge` to `SwiftUI.View`.
impl<Label: View, CurrentValueLabel: View, BoundsLabel: View, MarkedValueLabels: View> View
    for Gauge<Label, CurrentValueLabel, BoundsLabel, MarkedValueLabels>
{
    fn body(&self, main: MainThread) -> impl View {
        let _ = (
            self.absent,
            self.label,
            self.current_value_label,
            self.bounds_label,
            self.marked_value_labels,
        );
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GaugeStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration")
)]
pub struct GaugeStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GaugeStyleConfiguration {
    /// `SwiftUI.GaugeStyleConfiguration.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.GaugeStyleConfiguration.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GaugeStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> GaugeStyleConfigurationLabel {
        match self.absent {}
    }

    /// Sets `SwiftUI.GaugeStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&mut self, value: &GaugeStyleConfigurationLabel) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GaugeStyleConfiguration.currentValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentValueLabel"))]
    pub fn current_value_label(&self) -> Option<GaugeStyleConfigurationCurrentValueLabel> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GaugeStyleConfiguration.currentValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentValueLabel", set))]
    pub fn set_current_value_label(
        &mut self,
        value: Option<&GaugeStyleConfigurationCurrentValueLabel>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GaugeStyleConfiguration.minimumValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueLabel"))]
    pub fn minimum_value_label(&self) -> Option<GaugeStyleConfigurationMinimumValueLabel> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GaugeStyleConfiguration.minimumValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueLabel", set))]
    pub fn set_minimum_value_label(
        &mut self,
        value: Option<&GaugeStyleConfigurationMinimumValueLabel>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GaugeStyleConfiguration.maximumValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueLabel"))]
    pub fn maximum_value_label(&self) -> Option<GaugeStyleConfigurationMaximumValueLabel> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GaugeStyleConfiguration.maximumValueLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueLabel", set))]
    pub fn set_maximum_value_label(
        &mut self,
        value: Option<&GaugeStyleConfigurationMaximumValueLabel>,
    ) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.GaugeStyleConfiguration.CurrentValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.CurrentValueLabel")
)]
pub struct GaugeStyleConfigurationCurrentValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationCurrentValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GaugeStyleConfiguration.CurrentValueLabel` to `SwiftUI.View`.
impl View for GaugeStyleConfigurationCurrentValueLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GaugeStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.Label")
)]
pub struct GaugeStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GaugeStyleConfiguration.Label` to `SwiftUI.View`.
impl View for GaugeStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GaugeStyleConfiguration.MarkedValueLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GaugeStyleConfiguration.MarkedValueLabel")
)]
pub struct GaugeStyleConfigurationMarkedValueLabel {
    pub(crate) absent: Absent,
}

impl Clone for GaugeStyleConfigurationMarkedValueLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GaugeStyleConfiguration.MarkedValueLabel` to `SwiftUI.View`.
impl View for GaugeStyleConfigurationMarkedValueLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
