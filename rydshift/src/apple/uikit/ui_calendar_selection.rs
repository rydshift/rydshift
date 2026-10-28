// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UICalendarSelectionSingleDate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionSingleDate", main_actor)
)]
pub struct UiCalendarSelectionSingleDate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionSingleDate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionSingleDate {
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

    /// The value, where `object` is a `UIKit.UICalendarSelectionSingleDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionSingleDate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionSingleDate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionSingleDate {
    /// `UIKit.UICalendarSelectionSingleDate.selectedDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDate"))]
    pub fn selected_date(&self) -> Option<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionSingleDate.selectedDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDate", set))]
    pub fn set_selected_date(&self, value: Option<&DateComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionSingleDate.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected_date: Option<&DateComponents>, animated: bool) {
        let _ = (selected_date, animated);
        match self.absent {}
    }
}
