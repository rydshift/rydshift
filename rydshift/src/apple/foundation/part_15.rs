// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CachedUrlResponse {
    /// `Foundation.CachedURLResponse.init(response:data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(response:data:)"))]
    pub fn with_response_data(
        platform: Platform,
        response: &UrlResponse,
        data: &[u8],
    ) -> CachedUrlResponse {
        let _ = (response, data);
        platform.never()
    }

    /// `Foundation.CachedURLResponse.response`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "response"))]
    pub fn response(&self) -> UrlResponse {
        match self.absent {}
    }

    /// `Foundation.CachedURLResponse.data`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.CachedURLResponse.storagePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storagePolicy"))]
    pub fn storage_policy(&self) -> UrlCacheStoragePolicy {
        match self.absent {}
    }

    /// `Foundation.CachedURLResponse.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<CachedUrlResponse> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.CachedURLResponse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CachedUrlResponse {
        platform.never()
    }

    /// `Foundation.CachedURLResponse.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.CachedURLResponse.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.Calendar`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Calendar"))]
pub struct Calendar {
    pub(crate) absent: Absent,
}

impl Clone for Calendar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Calendar {
    /// `Foundation.Calendar.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.Calendar.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.Calendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.firstWeekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstWeekday"))]
    pub fn first_weekday(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.firstWeekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstWeekday", set))]
    pub fn set_first_weekday(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Calendar.minimumDaysInFirstWeek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDaysInFirstWeek"))]
    pub fn minimum_days_in_first_week(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Calendar.minimumDaysInFirstWeek`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumDaysInFirstWeek", set)
    )]
    pub fn set_minimum_days_in_first_week(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl Calendar {
    /// `Foundation.Calendar.date(byAdding:to:wrappingComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(byAdding:to:wrappingComponents:)")
    )]
    pub fn date_by_adding_to_wrapping_components(
        &self,
        components: &DateComponents,
        date: &Date,
        wrapping_components: bool,
    ) -> Option<Date> {
        let _ = (components, date, wrapping_components);
        match self.absent {}
    }

    /// `Foundation.Calendar.date(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(from:)"))]
    pub fn date_from(&self, components: &DateComponents) -> Option<Date> {
        let _ = components;
        match self.absent {}
    }

    /// `Foundation.Calendar.dateComponents(in:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dateComponents(in:from:)"))]
    pub fn date_components(&self, time_zone: &TimeZone, date: &Date) -> DateComponents {
        let _ = (time_zone, date);
        match self.absent {}
    }

    /// `Foundation.Calendar.startOfDay(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startOfDay(for:)"))]
    pub fn start_of_day(&self, date: &Date) -> Date {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDate(_:inSameDayAs:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDate(_:inSameDayAs:)"))]
    pub fn is_date(&self, date_1: &Date, date_2: &Date) -> bool {
        let _ = (date_1, date_2);
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInToday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInToday(_:)"))]
    pub fn is_date_in_today(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInYesterday(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInYesterday(_:)"))]
    pub fn is_date_in_yesterday(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInTomorrow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInTomorrow(_:)"))]
    pub fn is_date_in_tomorrow(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.isDateInWeekend(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInWeekend(_:)"))]
    pub fn is_date_in_weekend(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.Calendar.dateIntervalOfWeekend(containing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dateIntervalOfWeekend(containing:)")
    )]
    pub fn date_interval_of_weekend(&self, date: &Date) -> Option<DateInterval> {
        let _ = date;
        match self.absent {}
    }
}
