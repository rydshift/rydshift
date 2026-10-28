// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.ISO8601DateFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.ISO8601DateFormatter")
)]
pub struct Iso8601DateFormatter {
    pub(crate) absent: Absent,
}

impl Clone for Iso8601DateFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Iso8601DateFormatter {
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

    /// The value, where `object` is a `Foundation.ISO8601DateFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Iso8601DateFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Iso8601DateFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Iso8601DateFormatter {
    /// `Foundation.ISO8601DateFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.ISO8601DateFormatter.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ISO8601DateFormatter.formatOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatOptions"))]
    pub fn format_options(&self) -> Iso8601DateFormatterOptions {
        match self.absent {}
    }

    /// Sets `Foundation.ISO8601DateFormatter.formatOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatOptions", set))]
    pub fn set_format_options(&self, value: Iso8601DateFormatterOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ISO8601DateFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Iso8601DateFormatter {
        platform.never()
    }

    /// `Foundation.ISO8601DateFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string_from(&self, date: &Date) -> String {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.ISO8601DateFormatter.date(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(from:)"))]
    pub fn date(&self, string: &str) -> Option<Date> {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.ISO8601DateFormatter.string(from:timeZone:formatOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(from:timeZone:formatOptions:)")
    )]
    pub fn string_from_time_zone_format_options(
        platform: Platform,
        date: &Date,
        time_zone: &TimeZone,
        format_options: Iso8601DateFormatterOptions,
    ) -> String {
        let _ = (date, time_zone, format_options);
        platform.never()
    }

    /// `Foundation.ISO8601DateFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Iso8601DateFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.ISO8601DateFormatter.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.ISO8601DateFormatter.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ISO8601DateFormatter.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Iso8601DateFormatterOptions(pub usize);

impl Iso8601DateFormatterOptions {
    /// `Foundation.ISO8601DateFormatter.Options.withYear`.
    pub const WITH_YEAR: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(1);

    /// `Foundation.ISO8601DateFormatter.Options.withMonth`.
    pub const WITH_MONTH: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(2);

    /// `Foundation.ISO8601DateFormatter.Options.withWeekOfYear`.
    pub const WITH_WEEK_OF_YEAR: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(4);

    /// `Foundation.ISO8601DateFormatter.Options.withDay`.
    pub const WITH_DAY: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(16);

    /// `Foundation.ISO8601DateFormatter.Options.withTime`.
    pub const WITH_TIME: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(32);

    /// `Foundation.ISO8601DateFormatter.Options.withTimeZone`.
    pub const WITH_TIME_ZONE: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(64);

    /// `Foundation.ISO8601DateFormatter.Options.withSpaceBetweenDateAndTime`.
    pub const WITH_SPACE_BETWEEN_DATE_AND_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(128);

    /// `Foundation.ISO8601DateFormatter.Options.withDashSeparatorInDate`.
    pub const WITH_DASH_SEPARATOR_IN_DATE: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(256);

    /// `Foundation.ISO8601DateFormatter.Options.withColonSeparatorInTime`.
    pub const WITH_COLON_SEPARATOR_IN_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(512);

    /// `Foundation.ISO8601DateFormatter.Options.withColonSeparatorInTimeZone`.
    pub const WITH_COLON_SEPARATOR_IN_TIME_ZONE: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(1024);

    /// `Foundation.ISO8601DateFormatter.Options.withFractionalSeconds`.
    pub const WITH_FRACTIONAL_SECONDS: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(2048);

    /// `Foundation.ISO8601DateFormatter.Options.withFullDate`.
    pub const WITH_FULL_DATE: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(275);

    /// `Foundation.ISO8601DateFormatter.Options.withFullTime`.
    pub const WITH_FULL_TIME: Iso8601DateFormatterOptions = Iso8601DateFormatterOptions(1632);

    /// `Foundation.ISO8601DateFormatter.Options.withInternetDateTime`.
    pub const WITH_INTERNET_DATE_TIME: Iso8601DateFormatterOptions =
        Iso8601DateFormatterOptions(1907);
}

impl std::ops::BitOr for Iso8601DateFormatterOptions {
    type Output = Iso8601DateFormatterOptions;

    fn bitor(self, other: Iso8601DateFormatterOptions) -> Iso8601DateFormatterOptions {
        Iso8601DateFormatterOptions(self.0 | other.0)
    }
}

/// `Foundation.JSONDecoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.JSONDecoder"))]
pub struct JsonDecoder {
    pub(crate) absent: Absent,
}

impl Clone for JsonDecoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonDecoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &JsonDecoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}
