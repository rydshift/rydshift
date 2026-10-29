// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.DateIntervalFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.DateIntervalFormatter")
)]
pub struct DateIntervalFormatter {
    pub(crate) absent: Absent,
}

impl Clone for DateIntervalFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateIntervalFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.DateIntervalFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DateIntervalFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DateIntervalFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl DateIntervalFormatter {
    /// `Foundation.DateIntervalFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.dateTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateTemplate"))]
    pub fn date_template(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.dateTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateTemplate", set))]
    pub fn set_date_template(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle"))]
    pub fn date_style(&self) -> DateIntervalFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.dateStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateStyle", set))]
    pub fn set_date_style(&self, value: DateIntervalFormatterStyle) {
        let _ = value;
        match self.absent {}
    }
}

impl DateIntervalFormatter {
    /// `Foundation.DateIntervalFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle"))]
    pub fn time_style(&self) -> DateIntervalFormatterStyle {
        match self.absent {}
    }

    /// Sets `Foundation.DateIntervalFormatter.timeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeStyle", set))]
    pub fn set_time_style(&self, value: DateIntervalFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.string(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:to:)"))]
    pub fn string_from_to(&self, from_date: &Date, to_date: &Date) -> String {
        let _ = (from_date, to_date);
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from(&self, date_interval: &DateInterval) -> Option<String> {
        let _ = date_interval;
        match self.absent {}
    }

    /// `Foundation.DateIntervalFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<DateIntervalFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.DateIntervalFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DateIntervalFormatter {
        platform.never()
    }
}

/// `Foundation.DateIntervalFormatter.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.DateIntervalFormatter.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DateIntervalFormatterStyle(pub usize);

impl DateIntervalFormatterStyle {
    /// `Foundation.DateIntervalFormatter.Style.none`.
    pub const NONE: DateIntervalFormatterStyle = DateIntervalFormatterStyle(0);

    /// `Foundation.DateIntervalFormatter.Style.short`.
    pub const SHORT: DateIntervalFormatterStyle = DateIntervalFormatterStyle(1);

    /// `Foundation.DateIntervalFormatter.Style.medium`.
    pub const MEDIUM: DateIntervalFormatterStyle = DateIntervalFormatterStyle(2);

    /// `Foundation.DateIntervalFormatter.Style.long`.
    pub const LONG: DateIntervalFormatterStyle = DateIntervalFormatterStyle(3);

    /// `Foundation.DateIntervalFormatter.Style.full`.
    pub const FULL: DateIntervalFormatterStyle = DateIntervalFormatterStyle(4);
}

/// `Foundation.FileWrapper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.FileWrapper"))]
pub struct FileWrapper {
    pub(crate) absent: Absent,
}

impl Clone for FileWrapper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileWrapper {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.FileWrapper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<FileWrapper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &FileWrapper) -> bool {
        let _ = other;
        match self.absent {}
    }
}
