// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.InputStream`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.InputStream"))]
pub struct InputStream {
    pub(crate) absent: Absent,
}

impl Clone for InputStream {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InputStream {
    /// The value as a `Foundation.Stream`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_stream(&self) -> Stream {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.InputStream`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<InputStream> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &InputStream) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl InputStream {
    /// `Foundation.InputStream.hasBytesAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasBytesAvailable"))]
    pub fn has_bytes_available(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.InputStream.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> InputStream {
        let _ = data;
        platform.never()
    }

    /// `Foundation.InputStream.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> Option<InputStream> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.InputStream.init(fileAtPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileAtPath:)"))]
    pub fn with_file_at_path(platform: Platform, path: &str) -> Option<InputStream> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.InputStream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InputStream {
        platform.never()
    }
}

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

impl std::ops::BitOr for Iso8601DateFormatterOptions {
    type Output = Iso8601DateFormatterOptions;

    fn bitor(self, other: Iso8601DateFormatterOptions) -> Iso8601DateFormatterOptions {
        Iso8601DateFormatterOptions(self.0 | other.0)
    }
}
