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
    pub fn set_date_picker_elements(&self, value: NsDatePickerElementFlags) {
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

    /// `AppKit.NSDatePickerCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsDatePickerCellDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsDatePickerCellDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDatePickerCell {
    /// `AppKit.NSDatePickerCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDatePickerCell {
        main.never()
    }
}

/// `any AppKit.NSDatePickerCellDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSDatePickerCellDelegate")
)]
pub struct AnyNsDatePickerCellDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDatePickerCellDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDatePickerCellDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDatePickerCellDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsDatePickerCellDelegate {
    /// An object that conforms to `AppKit.NSDatePickerCellDelegate` by `value`'s impl of `NsDatePickerCellDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsDatePickerCellDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsDatePickerCellDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSDatePickerCellDelegate`, which a type conforms to through an adapter: `AnyNsDatePickerCellDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSDatePickerCellDelegate")
)]
pub trait NsDatePickerCellDelegate: Sized + 'static {}

/// `AppKit.NSDatePicker.ElementFlags`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSDatePicker.ElementFlags", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDatePickerElementFlags(pub usize);

impl std::ops::BitOr for NsDatePickerElementFlags {
    type Output = NsDatePickerElementFlags;

    fn bitor(self, other: NsDatePickerElementFlags) -> NsDatePickerElementFlags {
        NsDatePickerElementFlags(self.0 | other.0)
    }
}
