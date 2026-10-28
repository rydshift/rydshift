// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIButton.Configuration.Indicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.Indicator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popup"))]
    Popup,
}

/// `UIKit.UIButton.Configuration.MacIdiomStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.MacIdiomStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationMacIdiomStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bordered"))]
    Bordered,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "borderless"))]
    Borderless,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "borderlessTinted"))]
    BorderlessTinted,
}

/// `UIKit.UIButton.Configuration.Size`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.Size")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mini"))]
    Mini,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `UIKit.UIButton.Configuration.TitleAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.TitleAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationTitleAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `UIKit.UIButton.Role`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIButton.Role"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primary"))]
    Primary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancel"))]
    Cancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destructive"))]
    Destructive,
}

/// `UIKit.UICalendarSelection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelection", main_actor)
)]
pub struct UiCalendarSelection {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelection {
    /// `UIKit.UICalendarSelection.updateSelectableDates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateSelectableDates()"))]
    pub fn update_selectable_dates(&self) {
        match self.absent {}
    }
}

/// `UIKit.UICalendarSelectionMultiDate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionMultiDate", main_actor)
)]
pub struct UiCalendarSelectionMultiDate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionMultiDate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionMultiDate {
    /// The value as a `UIKit.UICalendarSelection`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_calendar_selection(&self) -> UiCalendarSelection {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarSelectionMultiDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionMultiDate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionMultiDate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionMultiDate {
    /// `UIKit.UICalendarSelectionMultiDate.selectedDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDates"))]
    pub fn selected_dates(&self) -> Vec<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionMultiDate.selectedDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDates", set))]
    pub fn set_selected_dates(&self, value: &[&DateComponents]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionMultiDate.setSelectedDates(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectedDates(_:animated:)")
    )]
    pub fn set_selected_dates_animated(&self, selected_dates: &[&DateComponents], animated: bool) {
        let _ = (selected_dates, animated);
        match self.absent {}
    }
}
