// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDataDetectorTypes {
    /// `UIKit.UIDataDetectorTypes.phoneNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "phoneNumber"))]
    pub fn phone_number(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.address`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "address"))]
    pub fn address(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.calendarEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "calendarEvent"))]
    pub fn calendar_event(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.shipmentTrackingNumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "shipmentTrackingNumber")
    )]
    pub fn shipment_tracking_number(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.flightNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "flightNumber"))]
    pub fn flight_number(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.lookupSuggestion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lookupSuggestion"))]
    pub fn lookup_suggestion(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.money`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "money"))]
    pub fn money(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.physicalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "physicalValue"))]
    pub fn physical_value(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }

    /// `UIKit.UIDataDetectorTypes.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> UiDataDetectorTypes {
        platform.never()
    }
}

/// `UIKit.UIDatePicker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDatePicker", main_actor)
)]
pub struct UiDatePicker {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDatePicker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDatePicker {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIDatePicker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDatePicker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDatePicker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDatePicker {
    /// `UIKit.UIDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode"))]
    pub fn date_picker_mode(&self) -> UiDatePickerMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode", set))]
    pub fn set_date_picker_mode(&self, value: UiDatePickerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Date {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date", set))]
    pub fn set_date(&self, value: &Date) {
        let _ = value;
        match self.absent {}
    }
}
