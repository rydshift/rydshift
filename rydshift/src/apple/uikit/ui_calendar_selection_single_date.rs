// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UICalendarSelectionWeekOfYear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionWeekOfYear", main_actor)
)]
pub struct UiCalendarSelectionWeekOfYear {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionWeekOfYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionWeekOfYear {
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

    /// The value, where `object` is a `UIKit.UICalendarSelectionWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionWeekOfYear> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionWeekOfYear) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionWeekOfYear {
    /// `UIKit.UICalendarSelectionWeekOfYear.selectedWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWeekOfYear"))]
    pub fn selected_week_of_year(&self) -> Option<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionWeekOfYear.selectedWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWeekOfYear", set))]
    pub fn set_selected_week_of_year(&self, value: Option<&DateComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionWeekOfYear.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected_week_of_year: Option<&DateComponents>, animated: bool) {
        let _ = (selected_week_of_year, animated);
        match self.absent {}
    }
}

/// `UIKit.UICalendarView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarView", main_actor)
)]
pub struct UiCalendarView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
