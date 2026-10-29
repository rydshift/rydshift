// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FormPresentationSizing {
    /// `SwiftUI.FormPresentationSizing.proposedSize(for:context:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "proposedSize(for:context:)"))]
    pub fn proposed_size(
        &self,
        root: &PresentationSizingRoot,
        context: &PresentationSizingContext,
    ) -> ProposedViewSize {
        let _ = (root, context);
        match self.absent {}
    }
}

/// `SwiftUI.FormStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormStyleConfiguration")
)]
pub struct FormStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for FormStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FormStyleConfiguration {
    /// `SwiftUI.FormStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> FormStyleConfigurationContent {
        match self.absent {}
    }
}

/// `SwiftUI.FormStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormStyleConfiguration.Content")
)]
pub struct FormStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for FormStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.FrameResizeDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.FrameResizeDirection.Set",
        available = "macOS 15.0"
    )
)]
pub struct FrameResizeDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for FrameResizeDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FrameResizeDirectionSet {
    /// `SwiftUI.FrameResizeDirection.Set.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "macOS 15.0")
    )]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.FrameResizeDirection.Set.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "macOS 15.0")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> FrameResizeDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.inward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inward", available = "macOS 15.0")
    )]
    pub fn inward(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.outward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "outward", available = "macOS 15.0")
    )]
    pub fn outward(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.all`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "all", available = "macOS 15.0")
    )]
    pub fn all(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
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
