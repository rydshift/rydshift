// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ByteCountFormatter {
    /// Sets `Foundation.ByteCountFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<ByteCountFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.ByteCountFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ByteCountFormatter {
        platform.never()
    }
}

/// `Foundation.ByteCountFormatter.CountStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ByteCountFormatter.CountStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ByteCountFormatterCountStyle(pub isize);

impl ByteCountFormatterCountStyle {
    /// `Foundation.ByteCountFormatter.CountStyle.file`.
    pub const FILE: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(0);

    /// `Foundation.ByteCountFormatter.CountStyle.memory`.
    pub const MEMORY: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(1);

    /// `Foundation.ByteCountFormatter.CountStyle.decimal`.
    pub const DECIMAL: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(2);

    /// `Foundation.ByteCountFormatter.CountStyle.binary`.
    pub const BINARY: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(3);
}

/// `Foundation.ByteCountFormatter.Units`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ByteCountFormatter.Units", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ByteCountFormatterUnits(pub usize);

impl std::ops::BitOr for ByteCountFormatterUnits {
    type Output = ByteCountFormatterUnits;

    fn bitor(self, other: ByteCountFormatterUnits) -> ByteCountFormatterUnits {
        ByteCountFormatterUnits(self.0 | other.0)
    }
}

impl ByteCountFormatterUnits {
    /// `Foundation.ByteCountFormatter.Units.useBytes`.
    pub const USE_BYTES: ByteCountFormatterUnits = ByteCountFormatterUnits(1);

    /// `Foundation.ByteCountFormatter.Units.useKB`.
    pub const USE_KB: ByteCountFormatterUnits = ByteCountFormatterUnits(2);

    /// `Foundation.ByteCountFormatter.Units.useMB`.
    pub const USE_MB: ByteCountFormatterUnits = ByteCountFormatterUnits(4);

    /// `Foundation.ByteCountFormatter.Units.useGB`.
    pub const USE_GB: ByteCountFormatterUnits = ByteCountFormatterUnits(8);

    /// `Foundation.ByteCountFormatter.Units.useTB`.
    pub const USE_TB: ByteCountFormatterUnits = ByteCountFormatterUnits(16);

    /// `Foundation.ByteCountFormatter.Units.usePB`.
    pub const USE_PB: ByteCountFormatterUnits = ByteCountFormatterUnits(32);

    /// `Foundation.ByteCountFormatter.Units.useEB`.
    pub const USE_EB: ByteCountFormatterUnits = ByteCountFormatterUnits(64);

    /// `Foundation.ByteCountFormatter.Units.useZB`.
    pub const USE_ZB: ByteCountFormatterUnits = ByteCountFormatterUnits(128);

    /// `Foundation.ByteCountFormatter.Units.useYBOrHigher`.
    pub const USE_YB_OR_HIGHER: ByteCountFormatterUnits = ByteCountFormatterUnits(65280);

    /// `Foundation.ByteCountFormatter.Units.useAll`.
    pub const USE_ALL: ByteCountFormatterUnits = ByteCountFormatterUnits(65535);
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
