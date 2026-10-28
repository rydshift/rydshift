// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Data {
    /// `Foundation.Data.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Data.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_str(
        platform: Platform,
        base_64_string: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<Data> {
        let _ = (base_64_string, options);
        platform.never()
    }

    /// `Foundation.Data.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_u8(
        platform: Platform,
        base_64_data: &[u8],
        options: NsDataBase64DecodingOptions,
    ) -> Option<Data> {
        let _ = (base_64_data, options);
        platform.never()
    }

    /// `Foundation.Data.base64EncodedString(options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "base64EncodedString(options:)")
    )]
    pub fn base64_encoded_string(&self, options: NsDataBase64EncodingOptions) -> String {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.Data.base64EncodedData(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData(options:)"))]
    pub fn base64_encoded_data(&self, options: NsDataBase64EncodingOptions) -> Vec<u8> {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.Data.init(referencing:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(referencing:)"))]
    pub fn with_referencing(platform: Platform, reference: &NsData) -> Data {
        let _ = reference;
        platform.never()
    }
}

/// `Foundation.Data.Iterator`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Data.Iterator"))]
pub struct DataIterator {
    pub(crate) absent: Absent,
}

impl Clone for DataIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DataIterator {
    /// `Foundation.Data.Iterator.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<u8> {
        match self.absent {}
    }
}

/// `Foundation.Date`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Date"))]
pub struct Date {
    pub(crate) absent: Absent,
}

impl Clone for Date {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Date {
    /// `Foundation.Date.ISO8601Format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ISO8601Format(_:)"))]
    pub fn iso8601_format(&self, style: &DateIso8601FormatStyle) -> String {
        let _ = style;
        match self.absent {}
    }

    /// `Foundation.Date.formatted(date:time:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted(date:time:)"))]
    pub fn formatted_date_time(
        &self,
        date: &DateFormatStyleDateStyle,
        time: &DateFormatStyleTimeStyle,
    ) -> String {
        let _ = (date, time);
        match self.absent {}
    }

    /// `Foundation.Date.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Date.timeIntervalBetween1970AndReferenceDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeIntervalBetween1970AndReferenceDate")
    )]
    pub fn time_interval_between1970_and_reference_date(platform: Platform) -> f64 {
        platform.never()
    }

    /// `Foundation.Date.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Date {
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSinceNow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSinceNow:)"))]
    pub fn with_time_interval_since_now(platform: Platform, time_interval_since_now: f64) -> Date {
        let _ = time_interval_since_now;
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSince1970:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeIntervalSince1970:)"))]
    pub fn with_time_interval_since1970(platform: Platform, time_interval_since_1970: f64) -> Date {
        let _ = time_interval_since_1970;
        platform.never()
    }

    /// `Foundation.Date.init(timeInterval:since:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(timeInterval:since:)"))]
    pub fn with_time_interval_since(platform: Platform, time_interval: f64, date: &Date) -> Date {
        let _ = (time_interval, date);
        platform.never()
    }

    /// `Foundation.Date.init(timeIntervalSinceReferenceDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(timeIntervalSinceReferenceDate:)")
    )]
    pub fn with_time_interval_since_reference_date(platform: Platform, ti: f64) -> Date {
        let _ = ti;
        platform.never()
    }

    /// `Foundation.Date.timeIntervalSince(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "timeIntervalSince(_:)"))]
    pub fn time_interval_since(&self, date: &Date) -> f64 {
        let _ = date;
        match self.absent {}
    }
}
