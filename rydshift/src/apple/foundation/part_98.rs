// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Stream {
    /// `Foundation.Stream.open()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "open()"))]
    pub fn open(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Stream.remove(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(from:forMode:)"))]
    pub fn remove(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Stream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Stream {
        platform.never()
    }
}

/// `Swift.String`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Swift.String"))]
#[derive(Clone, Copy)]
pub struct SwiftString {
    absent: Absent,
}

impl SwiftString {
    /// `Swift.String(_:)`: `text` as Swift's.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, text: &str) -> SwiftString {
        let _ = text;
        platform.never()
    }

    /// `Swift.String.description`: the text as Rust's.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.TimeZone`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.TimeZone"))]
pub struct TimeZone {
    pub(crate) absent: Absent,
}

impl Clone for TimeZone {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TimeZone {
    /// `Foundation.TimeZone.knownTimeZoneIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "knownTimeZoneIdentifiers")
    )]
    pub fn known_time_zone_identifiers(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.TimeZone.timeZoneDataVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeZoneDataVersion")
    )]
    pub fn time_zone_data_version(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.TimeZone.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> Option<TimeZone> {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.TimeZone.init(secondsFromGMT:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(secondsFromGMT:)"))]
    pub fn with_seconds_from_gmt(platform: Platform, seconds: isize) -> Option<TimeZone> {
        let _ = seconds;
        platform.never()
    }

    /// `Foundation.TimeZone.init(abbreviation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(abbreviation:)"))]
    pub fn with_abbreviation(platform: Platform, abbreviation: &str) -> Option<TimeZone> {
        let _ = abbreviation;
        platform.never()
    }

    /// `Foundation.TimeZone.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.TimeZone.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.TimeZone.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.TimeZone.secondsFromGMT(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "secondsFromGMT(for:)"))]
    pub fn seconds_from_gmt(&self, date: &Date) -> isize {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.TimeZone.abbreviation(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abbreviation(for:)"))]
    pub fn abbreviation(&self, date: &Date) -> Option<String> {
        let _ = date;
        match self.absent {}
    }
}

impl TimeZone {
    /// `Foundation.TimeZone.isDaylightSavingTime(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDaylightSavingTime(for:)"))]
    pub fn is_daylight_saving_time(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.TimeZone.daylightSavingTimeOffset(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "daylightSavingTimeOffset(for:)")
    )]
    pub fn daylight_saving_time_offset(&self, date: &Date) -> f64 {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.TimeZone.nextDaylightSavingTimeTransition(after:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDaylightSavingTimeTransition(after:)")
    )]
    pub fn next_daylight_saving_time_transition_after(&self, date: &Date) -> Option<Date> {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.TimeZone.nextDaylightSavingTimeTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "nextDaylightSavingTimeTransition")
    )]
    pub fn next_daylight_saving_time_transition(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.TimeZone.gmt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gmt"))]
    pub fn gmt(platform: Platform) -> TimeZone {
        platform.never()
    }

    /// `Foundation.TimeZone.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.TimeZone.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.TimeZone.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
