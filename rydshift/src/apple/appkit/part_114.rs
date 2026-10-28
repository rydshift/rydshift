// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePickerCell {
    /// `AppKit.NSDatePickerCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsDatePickerCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSDatePickerCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsDatePickerCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDatePickerCell.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle"))]
    pub fn date_picker_style(&self) -> NsDatePickerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle", set))]
    pub fn set_date_picker_style(&self, value: NsDatePickerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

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
