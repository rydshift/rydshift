// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl DatePickerStyleConfiguration {
    /// `SwiftUI.DatePickerStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> DatePickerStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.DatePickerStyleConfiguration.selection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selection"))]
    pub fn selection(&self) -> Date {
        match self.absent {}
    }

    /// Sets `SwiftUI.DatePickerStyleConfiguration.selection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selection", set))]
    pub fn set_selection(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DatePickerStyleConfiguration.minimumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDate"))]
    pub fn minimum_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `SwiftUI.DatePickerStyleConfiguration.minimumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDate", set))]
    pub fn set_minimum_date(&mut self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DatePickerStyleConfiguration.maximumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDate"))]
    pub fn maximum_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `SwiftUI.DatePickerStyleConfiguration.maximumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDate", set))]
    pub fn set_maximum_date(&mut self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DatePickerStyleConfiguration.displayedComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayedComponents"))]
    pub fn displayed_components(&self) -> DatePickerComponents {
        match self.absent {}
    }

    /// Sets `SwiftUI.DatePickerStyleConfiguration.displayedComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayedComponents", set))]
    pub fn set_displayed_components(&mut self, value: &DatePickerComponents) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DatePickerStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DatePickerStyleConfiguration.Label")
)]
pub struct DatePickerStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for DatePickerStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DefaultButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultButtonStyle")
)]
pub struct DefaultButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultButtonStyle {
    /// `SwiftUI.DefaultButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultButtonStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultDatePickerStyle")
)]
pub struct DefaultDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultDatePickerStyle {
    /// `SwiftUI.DefaultDatePickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> DefaultDatePickerStyle {
        main.never()
    }
}

/// `SwiftUI.DefaultDateProgressLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultDateProgressLabel")
)]
pub struct DefaultDateProgressLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultDateProgressLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DefaultDocumentGroupLaunchActions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultDocumentGroupLaunchActions")
)]
pub struct DefaultDocumentGroupLaunchActions {
    pub(crate) absent: Absent,
}

impl Clone for DefaultDocumentGroupLaunchActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultDocumentGroupLaunchActions {
    /// `SwiftUI.DefaultDocumentGroupLaunchActions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultDocumentGroupLaunchActions {
        platform.never()
    }
}
