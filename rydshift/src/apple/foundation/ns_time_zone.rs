// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSTimeZone`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSTimeZone"))]
pub struct NsTimeZone {
    pub(crate) absent: Absent,
}

impl Clone for NsTimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTimeZone {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSTimeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTimeZone> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTimeZone) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTimeZone {
    /// `Foundation.NSTimeZone.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.data`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.secondsFromGMT(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "secondsFromGMT(for:)"))]
    pub fn seconds_from_gmt_for(&self, a_date: &Date) -> isize {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.abbreviation(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abbreviation(for:)"))]
    pub fn abbreviation_for(&self, a_date: &Date) -> Option<String> {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.isDaylightSavingTime(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDaylightSavingTime(for:)"))]
    pub fn is_daylight_saving_time_for(&self, a_date: &Date) -> bool {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.daylightSavingTimeOffset(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "daylightSavingTimeOffset(for:)")
    )]
    pub fn daylight_saving_time_offset_for(&self, a_date: &Date) -> f64 {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.nextDaylightSavingTimeTransition(after:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDaylightSavingTimeTransition(after:)")
    )]
    pub fn next_daylight_saving_time_transition_after(&self, a_date: &Date) -> Option<Date> {
        let _ = a_date;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTimeZone> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSTimeZone.system`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "system"))]
    pub fn system(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.NSTimeZone.resetSystemTimeZone()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "resetSystemTimeZone()")
    )]
    pub fn reset_system_time_zone(platform: Platform) {
        platform.never()
    }
}

impl NsTimeZone {
    /// `Foundation.NSTimeZone.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// Sets `Foundation.NSTimeZone.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default", set))]
    pub fn set_default(platform: Platform, value: &TimeZone) {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSTimeZone.local`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "local"))]
    pub fn local(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.NSTimeZone.knownTimeZoneNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "knownTimeZoneNames"))]
    pub fn known_time_zone_names(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSTimeZone.timeZoneDataVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeZoneDataVersion")
    )]
    pub fn time_zone_data_version(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.NSTimeZone.secondsFromGMT`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondsFromGMT"))]
    pub fn seconds_from_gmt(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.abbreviation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "abbreviation"))]
    pub fn abbreviation(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.isDaylightSavingTime`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDaylightSavingTime"))]
    pub fn is_daylight_saving_time(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.daylightSavingTimeOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "daylightSavingTimeOffset"))]
    pub fn daylight_saving_time_offset(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.nextDaylightSavingTimeTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "nextDaylightSavingTimeTransition")
    )]
    pub fn next_daylight_saving_time_transition(&self) -> Option<Date> {
        match self.absent {}
    }
}
