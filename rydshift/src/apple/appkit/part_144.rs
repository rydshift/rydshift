// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePickerCell {
    /// `AppKit.NSDatePickerCell.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode"))]
    pub fn date_picker_mode(&self) -> NsDatePickerMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode", set))]
    pub fn set_date_picker_mode(&self, value: NsDatePickerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements"))]
    pub fn date_picker_elements(&self) -> NsDatePickerElementFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements", set))]
    pub fn set_date_picker_elements(&self, value: &NsDatePickerElementFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDatePickerCell {
    /// `AppKit.NSDatePickerCell.dateValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateValue"))]
    pub fn date_value(&self) -> Date {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.dateValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateValue", set))]
    pub fn set_date_value(&self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval"))]
    pub fn time_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.timeInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeInterval", set))]
    pub fn set_time_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.minDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minDate"))]
    pub fn min_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.minDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minDate", set))]
    pub fn set_min_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.maxDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxDate"))]
    pub fn max_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.maxDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxDate", set))]
    pub fn set_max_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDatePickerCell {
        main.never()
    }
}

/// `AppKit.NSDatePicker.ElementFlags`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDatePicker.ElementFlags")
)]
pub struct NsDatePickerElementFlags {
    pub(crate) absent: Absent,
}

impl Clone for NsDatePickerElementFlags {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDatePickerElementFlags {
    /// `AppKit.NSDatePicker.ElementFlags.hourMinute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hourMinute", main_actor)
    )]
    pub fn hour_minute(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.hourMinuteSecond`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hourMinuteSecond", main_actor)
    )]
    pub fn hour_minute_second(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.timeZone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeZone", main_actor)
    )]
    pub fn time_zone(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.yearMonth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "yearMonth", main_actor)
    )]
    pub fn year_month(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.yearMonthDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "yearMonthDay", main_actor)
    )]
    pub fn year_month_day(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "era", main_actor))]
    pub fn era(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }
}

/// `AppKit.NSDatePicker.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDatePicker.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDatePickerMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "single"))]
    Single,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "range"))]
    Range,
}

/// `AppKit.NSDatePicker.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDatePicker.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textFieldAndStepper"))]
    TextFieldAndStepper,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clockAndCalendar"))]
    ClockAndCalendar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textField"))]
    TextField,
}
