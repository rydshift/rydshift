// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePicker {
    /// `AppKit.NSDatePicker.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle"))]
    pub fn date_picker_style(&self) -> NsDatePickerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle", set))]
    pub fn set_date_picker_style(&self, value: NsDatePickerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled"))]
    pub fn is_bezeled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled", set))]
    pub fn set_is_bezeled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDatePicker {
    /// `AppKit.NSDatePicker.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode"))]
    pub fn date_picker_mode(&self) -> NsDatePickerMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode", set))]
    pub fn set_date_picker_mode(&self, value: NsDatePickerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements"))]
    pub fn date_picker_elements(&self) -> NsDatePickerElementFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements", set))]
    pub fn set_date_picker_elements(&self, value: &NsDatePickerElementFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }
}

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
