// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Content: View> ControlGroup<Content> {
    /// `SwiftUI.ControlGroup.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(content:)", builder = "content")
    )]
    pub fn with_content(platform: Platform, content: Content) -> ControlGroup<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration")
)]
pub struct ControlGroupStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ControlGroupStyleConfiguration {
    /// `SwiftUI.ControlGroupStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> ControlGroupStyleConfigurationContent {
        match self.absent {}
    }

    /// `SwiftUI.ControlGroupStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> ControlGroupStyleConfigurationLabel {
        match self.absent {}
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration.Content")
)]
pub struct ControlGroupStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ControlGroupStyleConfiguration.Content` to `SwiftUI.View`.
impl View for ControlGroupStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration.Label")
)]
pub struct ControlGroupStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ControlGroupStyleConfiguration.Label` to `SwiftUI.View`.
impl View for ControlGroupStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ControlSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ControlSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ControlSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mini"))]
    Mini,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extraLarge"))]
    ExtraLarge,
}

/// `SwiftUI.DatePicker`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DatePicker"))]
pub struct DatePicker<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for DatePicker<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DatePicker` to `SwiftUI.View`.
impl<Label: View> View for DatePicker<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> DatePicker<Label> {
    /// `SwiftUI.DatePicker.init(selection:displayedComponents:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(selection:displayedComponents:label:)",
            builder = "label"
        )
    )]
    pub fn with_selection_displayed_components_label(
        platform: Platform,
        selection: &Binding<Date>,
        displayed_components: &DatePickerComponents,
        label: Label,
    ) -> DatePicker<Label> {
        let _ = (selection, displayed_components, label);
        platform.never()
    }
}

/// `SwiftUI.DatePickerComponents`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DatePickerComponents")
)]
pub struct DatePickerComponents {
    pub(crate) absent: Absent,
}

impl Clone for DatePickerComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DatePickerComponents {
    /// `SwiftUI.DatePickerComponents.hourAndMinute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hourAndMinute"))]
    pub fn hour_and_minute(platform: Platform) -> DatePickerComponents {
        platform.never()
    }

    /// `SwiftUI.DatePickerComponents.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "date"))]
    pub fn date(platform: Platform) -> DatePickerComponents {
        platform.never()
    }
}

/// `SwiftUI.DatePickerStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DatePickerStyleConfiguration")
)]
pub struct DatePickerStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for DatePickerStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
