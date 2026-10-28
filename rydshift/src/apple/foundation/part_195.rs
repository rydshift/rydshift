// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTimeZone {
    /// `Foundation.NSTimeZone.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, a_time_zone: &TimeZone) -> bool {
        let _ = a_time_zone;
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.localizedName(_:locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "localizedName(_:locale:)"))]
    pub fn localized_name(
        &self,
        style: NsTimeZoneNameStyle,
        locale: Option<&Locale>,
    ) -> Option<String> {
        let _ = (style, locale);
        match self.absent {}
    }

    /// `Foundation.NSTimeZone.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, tz_name: &str) -> Option<NsTimeZone> {
        let _ = tz_name;
        platform.never()
    }

    /// `Foundation.NSTimeZone.init(name:data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:data:)"))]
    pub fn with_name_data(
        platform: Platform,
        tz_name: &str,
        a_data: Option<&[u8]>,
    ) -> Option<NsTimeZone> {
        let _ = (tz_name, a_data);
        platform.never()
    }

    /// `Foundation.NSTimeZone.init(forSecondsFromGMT:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forSecondsFromGMT:)"))]
    pub fn with_for_seconds_from_gmt(platform: Platform, seconds: isize) -> NsTimeZone {
        let _ = seconds;
        platform.never()
    }

    /// `Foundation.NSTimeZone.init(abbreviation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(abbreviation:)"))]
    pub fn with_abbreviation(platform: Platform, abbreviation: &str) -> Option<NsTimeZone> {
        let _ = abbreviation;
        platform.never()
    }

    /// `Foundation.NSTimeZone.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTimeZone {
        platform.never()
    }
}

/// `Foundation.NSTimeZone.NameStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSTimeZone.NameStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTimeZoneNameStyle(pub isize);

impl NsTimeZoneNameStyle {
    /// `Foundation.NSTimeZone.NameStyle.standard`.
    pub const STANDARD: NsTimeZoneNameStyle = NsTimeZoneNameStyle(0);

    /// `Foundation.NSTimeZone.NameStyle.shortStandard`.
    pub const SHORT_STANDARD: NsTimeZoneNameStyle = NsTimeZoneNameStyle(1);

    /// `Foundation.NSTimeZone.NameStyle.daylightSaving`.
    pub const DAYLIGHT_SAVING: NsTimeZoneNameStyle = NsTimeZoneNameStyle(2);

    /// `Foundation.NSTimeZone.NameStyle.shortDaylightSaving`.
    pub const SHORT_DAYLIGHT_SAVING: NsTimeZoneNameStyle = NsTimeZoneNameStyle(3);

    /// `Foundation.NSTimeZone.NameStyle.generic`.
    pub const GENERIC: NsTimeZoneNameStyle = NsTimeZoneNameStyle(4);

    /// `Foundation.NSTimeZone.NameStyle.shortGeneric`.
    pub const SHORT_GENERIC: NsTimeZoneNameStyle = NsTimeZoneNameStyle(5);
}

/// `Foundation.NSUbiquitousKeyValueStore`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUbiquitousKeyValueStore")
)]
pub struct NsUbiquitousKeyValueStore {
    absent: Absent,
}

impl Clone for NsUbiquitousKeyValueStore {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUbiquitousKeyValueStore {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUbiquitousKeyValueStore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUbiquitousKeyValueStore> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUbiquitousKeyValueStore) -> bool {
        let _ = other;
        match self.absent {}
    }
}
