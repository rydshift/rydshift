// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Progress {
    /// `Foundation.Progress.isOld`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isOld", available = "macOS 15.0")
    )]
    pub fn is_old(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Progress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Progress {
        platform.never()
    }
}

/// `Foundation.RelativeDateTimeFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.RelativeDateTimeFormatter")
)]
pub struct RelativeDateTimeFormatter {
    pub(crate) absent: Absent,
}

impl Clone for RelativeDateTimeFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RelativeDateTimeFormatter {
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

    /// The value, where `object` is a `Foundation.RelativeDateTimeFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<RelativeDateTimeFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &RelativeDateTimeFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl RelativeDateTimeFormatter {
    /// `Foundation.RelativeDateTimeFormatter.dateTimeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateTimeStyle"))]
    pub fn date_time_style(&self) -> RelativeDateTimeFormatterDateTimeStyle {
        match self.absent {}
    }

    /// Sets `Foundation.RelativeDateTimeFormatter.dateTimeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dateTimeStyle", set))]
    pub fn set_date_time_style(&self, value: RelativeDateTimeFormatterDateTimeStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle"))]
    pub fn units_style(&self) -> RelativeDateTimeFormatterUnitsStyle {
        match self.absent {}
    }

    /// Sets `Foundation.RelativeDateTimeFormatter.unitsStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitsStyle", set))]
    pub fn set_units_style(&self, value: RelativeDateTimeFormatterUnitsStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.RelativeDateTimeFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `Foundation.RelativeDateTimeFormatter.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.RelativeDateTimeFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }
}

impl RelativeDateTimeFormatter {
    /// `Foundation.RelativeDateTimeFormatter.localizedString(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "localizedString(from:)"))]
    pub fn localized_string_from(&self, date_components: &DateComponents) -> String {
        let _ = date_components;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.localizedString(fromTimeInterval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(fromTimeInterval:)")
    )]
    pub fn localized_string_from_time_interval(&self, time_interval: f64) -> String {
        let _ = time_interval;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.localizedString(for:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(for:relativeTo:)")
    )]
    pub fn localized_string_for_relative_to(&self, date: &Date, reference_date: &Date) -> String {
        let _ = (date, reference_date);
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.RelativeDateTimeFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<RelativeDateTimeFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.RelativeDateTimeFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> RelativeDateTimeFormatter {
        platform.never()
    }
}

/// `Foundation.RelativeDateTimeFormatter.DateTimeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.RelativeDateTimeFormatter.DateTimeStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelativeDateTimeFormatterDateTimeStyle(pub isize);

impl RelativeDateTimeFormatterDateTimeStyle {
    /// `Foundation.RelativeDateTimeFormatter.DateTimeStyle.numeric`.
    pub const NUMERIC: RelativeDateTimeFormatterDateTimeStyle =
        RelativeDateTimeFormatterDateTimeStyle(0);

    /// `Foundation.RelativeDateTimeFormatter.DateTimeStyle.named`.
    pub const NAMED: RelativeDateTimeFormatterDateTimeStyle =
        RelativeDateTimeFormatterDateTimeStyle(1);
}

/// `Foundation.RelativeDateTimeFormatter.UnitsStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.RelativeDateTimeFormatter.UnitsStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelativeDateTimeFormatterUnitsStyle(pub isize);

impl RelativeDateTimeFormatterUnitsStyle {
    /// `Foundation.RelativeDateTimeFormatter.UnitsStyle.full`.
    pub const FULL: RelativeDateTimeFormatterUnitsStyle = RelativeDateTimeFormatterUnitsStyle(0);

    /// `Foundation.RelativeDateTimeFormatter.UnitsStyle.spellOut`.
    pub const SPELL_OUT: RelativeDateTimeFormatterUnitsStyle =
        RelativeDateTimeFormatterUnitsStyle(1);

    /// `Foundation.RelativeDateTimeFormatter.UnitsStyle.short`.
    pub const SHORT: RelativeDateTimeFormatterUnitsStyle = RelativeDateTimeFormatterUnitsStyle(2);

    /// `Foundation.RelativeDateTimeFormatter.UnitsStyle.abbreviated`.
    pub const ABBREVIATED: RelativeDateTimeFormatterUnitsStyle =
        RelativeDateTimeFormatterUnitsStyle(3);
}
