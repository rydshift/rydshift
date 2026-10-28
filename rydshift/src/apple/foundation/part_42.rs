// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DateFormatStyleSymbolTimeZone {
    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.specificName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "specificName(_:)"))]
    pub fn specific_name(
        platform: Platform,
        width: DateFormatStyleSymbolTimeZoneWidth,
    ) -> DateFormatStyleSymbolTimeZone {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.genericName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "genericName(_:)"))]
    pub fn generic_name(
        platform: Platform,
        width: DateFormatStyleSymbolTimeZoneWidth,
    ) -> DateFormatStyleSymbolTimeZone {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.iso8601(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "iso8601(_:)"))]
    pub fn iso8601(
        platform: Platform,
        width: DateFormatStyleSymbolTimeZoneWidth,
    ) -> DateFormatStyleSymbolTimeZone {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.localizedGMT(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "localizedGMT(_:)"))]
    pub fn localized_gmt(
        platform: Platform,
        width: DateFormatStyleSymbolTimeZoneWidth,
    ) -> DateFormatStyleSymbolTimeZone {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.identifier(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "identifier(_:)"))]
    pub fn identifier(
        platform: Platform,
        width: DateFormatStyleSymbolTimeZoneWidth,
    ) -> DateFormatStyleSymbolTimeZone {
        let _ = width;
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.exemplarLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exemplarLocation"))]
    pub fn exemplar_location(platform: Platform) -> DateFormatStyleSymbolTimeZone {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.genericLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericLocation"))]
    pub fn generic_location(platform: Platform) -> DateFormatStyleSymbolTimeZone {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.TimeZone.omitted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitted"))]
    pub fn omitted(platform: Platform) -> DateFormatStyleSymbolTimeZone {
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.TimeZone.Width`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.Date.FormatStyle.Symbol.TimeZone.Width")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DateFormatStyleSymbolTimeZoneWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "short"))]
    Short,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "long"))]
    Long,
}

/// `Foundation.Date.FormatStyle.Symbol.VerbatimHour`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.VerbatimHour")
)]
pub struct DateFormatStyleSymbolVerbatimHour {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolVerbatimHour {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolVerbatimHour {
    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.defaultDigits(clock:hourCycle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultDigits(clock:hourCycle:)")
    )]
    pub fn default_digits(
        platform: Platform,
        clock: &DateFormatStyleSymbolVerbatimHourClock,
        hour_cycle: &DateFormatStyleSymbolVerbatimHourHourCycle,
    ) -> DateFormatStyleSymbolVerbatimHour {
        let _ = (clock, hour_cycle);
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.twoDigits(clock:hourCycle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "twoDigits(clock:hourCycle:)")
    )]
    pub fn two_digits(
        platform: Platform,
        clock: &DateFormatStyleSymbolVerbatimHourClock,
        hour_cycle: &DateFormatStyleSymbolVerbatimHourHourCycle,
    ) -> DateFormatStyleSymbolVerbatimHour {
        let _ = (clock, hour_cycle);
        platform.never()
    }
}

/// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock")
)]
pub struct DateFormatStyleSymbolVerbatimHourClock {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolVerbatimHourClock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolVerbatimHourClock {
    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.twelveHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twelveHour"))]
    pub fn twelve_hour(platform: Platform) -> DateFormatStyleSymbolVerbatimHourClock {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.twentyFourHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "twentyFourHour"))]
    pub fn twenty_four_hour(platform: Platform) -> DateFormatStyleSymbolVerbatimHourClock {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.Clock.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle")
)]
pub struct DateFormatStyleSymbolVerbatimHourHourCycle {
    pub(crate) absent: Absent,
}

impl Clone for DateFormatStyleSymbolVerbatimHourHourCycle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DateFormatStyleSymbolVerbatimHourHourCycle {
    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.zeroBased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroBased"))]
    pub fn zero_based(platform: Platform) -> DateFormatStyleSymbolVerbatimHourHourCycle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.oneBased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneBased"))]
    pub fn one_based(platform: Platform) -> DateFormatStyleSymbolVerbatimHourHourCycle {
        platform.never()
    }

    /// `Foundation.Date.FormatStyle.Symbol.VerbatimHour.HourCycle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
