// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePicker {
    /// `AppKit.NSDatePicker.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.dateValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateValue"))]
    pub fn date_value(&self) -> Date {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.dateValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateValue", set))]
    pub fn set_date_value(&self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval"))]
    pub fn time_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval", set))]
    pub fn set_time_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.minDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minDate"))]
    pub fn min_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.minDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minDate", set))]
    pub fn set_min_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.maxDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxDate"))]
    pub fn max_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.maxDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxDate", set))]
    pub fn set_max_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDatePicker {
    /// `AppKit.NSDatePicker.presentsCalendarOverlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentsCalendarOverlay"))]
    pub fn presents_calendar_overlay(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.presentsCalendarOverlay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "presentsCalendarOverlay", set)
    )]
    pub fn set_presents_calendar_overlay(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsDatePicker {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSDatePicker.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsDatePicker> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDatePicker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDatePicker {
        main.never()
    }
}

/// `AppKit.NSDatePickerCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDatePickerCell", main_actor)
)]
pub struct NsDatePickerCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDatePickerCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDatePickerCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDatePickerCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDatePickerCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDatePickerCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
