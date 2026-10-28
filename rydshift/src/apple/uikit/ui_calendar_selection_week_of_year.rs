// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiCalendarView {
    /// `UIKit.UICalendarView.selectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionBehavior"))]
    pub fn selection_behavior(&self) -> Option<UiCalendarSelection> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.selectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionBehavior", set))]
    pub fn set_selection_behavior(&self, value: Option<&UiCalendarSelection>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.fontDesign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDesign"))]
    pub fn font_design(&self) -> UiFontDescriptorSystemDesign {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.fontDesign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDesign", set))]
    pub fn set_font_design(&self, value: &UiFontDescriptorSystemDesign) {
        let _ = value;
        match self.absent {}
    }
}
