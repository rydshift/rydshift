// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendar {
    /// `Foundation.NSCalendar.isDateInWeekend(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDateInWeekend(_:)"))]
    pub fn is_date_in_weekend(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.components(_:from:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "components(_:from:to:options:)")
    )]
    pub fn components_from_to_options_date_components_date_components(
        &self,
        unit_flags: NsCalendarUnit,
        starting_date_comp: &DateComponents,
        result_date_comp: &DateComponents,
        options: NsCalendarOptions,
    ) -> DateComponents {
        let _ = (unit_flags, starting_date_comp, result_date_comp, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(byAdding:value:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(byAdding:value:to:options:)")
    )]
    pub fn date_by_adding_value_to_options(
        &self,
        unit: NsCalendarUnit,
        value: isize,
        date: &Date,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (unit, value, date, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matching:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matching:options:)")
    )]
    pub fn next_date_after_matching_options(
        &self,
        date: &Date,
        comps: &DateComponents,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, comps, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matching:value:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matching:value:options:)")
    )]
    pub fn next_date_after_matching_value_options(
        &self,
        date: &Date,
        unit: NsCalendarUnit,
        value: isize,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, unit, value, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.nextDate(after:matchingHour:minute:second:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextDate(after:matchingHour:minute:second:options:)")
    )]
    pub fn next_date_after_matching_hour_minute_second_options(
        &self,
        date: &Date,
        hour_value: isize,
        minute_value: isize,
        second_value: isize,
        options: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (date, hour_value, minute_value, second_value, options);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(bySettingUnit:value:of:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(bySettingUnit:value:of:options:)")
    )]
    pub fn date_by_setting_unit_value_of_options(
        &self,
        unit: NsCalendarUnit,
        v: isize,
        date: &Date,
        opts: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (unit, v, date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(bySettingHour:minute:second:of:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "date(bySettingHour:minute:second:of:options:)")
    )]
    pub fn date_by_setting_hour_minute_second_of_options(
        &self,
        h: isize,
        m: isize,
        s: isize,
        date: &Date,
        opts: NsCalendarOptions,
    ) -> Option<Date> {
        let _ = (h, m, s, date, opts);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.date(_:matchesComponents:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "date(_:matchesComponents:)"))]
    pub fn date_matches_components(&self, date: &Date, components: &DateComponents) -> bool {
        let _ = (date, components);
        match self.absent {}
    }

    /// `Foundation.NSCalendar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCalendar> {
        let _ = coder;
        platform.never()
    }
}

impl NsCalendar {
    /// `Foundation.NSCalendar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCalendar {
        platform.never()
    }

    /// `Foundation.NSCalendar.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSCalendar.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSCalendar.Identifier")
)]
pub struct NsCalendarIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsCalendarIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCalendarIdentifier {
    /// `Foundation.NSCalendar.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsCalendarIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsCalendarIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.gregorian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gregorian"))]
    pub fn gregorian(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.buddhist`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "buddhist"))]
    pub fn buddhist(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.chinese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "chinese"))]
    pub fn chinese(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.coptic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coptic"))]
    pub fn coptic(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ethiopicAmeteMihret`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ethiopicAmeteMihret")
    )]
    pub fn ethiopic_amete_mihret(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ethiopicAmeteAlem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ethiopicAmeteAlem"))]
    pub fn ethiopic_amete_alem(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.hebrew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hebrew"))]
    pub fn hebrew(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ISO8601`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ISO8601"))]
    pub fn iso8601(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }
}
