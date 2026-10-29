// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleComponents {
    /// `Foundation.Locale.Components.languageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageComponents"))]
    pub fn language_components(&self) -> LocaleLanguageComponents {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.languageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageComponents", set))]
    pub fn set_language_components(&mut self, value: &LocaleLanguageComponents) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.collation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collation"))]
    pub fn collation(&self) -> Option<LocaleCollation> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.collation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collation", set))]
    pub fn set_collation(&mut self, value: Option<&LocaleCollation>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.currency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currency"))]
    pub fn currency(&self) -> Option<LocaleCurrency> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.currency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currency", set))]
    pub fn set_currency(&mut self, value: Option<&LocaleCurrency>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.numberingSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberingSystem"))]
    pub fn numbering_system(&self) -> Option<LocaleNumberingSystem> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.numberingSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberingSystem", set))]
    pub fn set_numbering_system(&mut self, value: Option<&LocaleNumberingSystem>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.firstDayOfWeek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstDayOfWeek"))]
    pub fn first_day_of_week(&self) -> Option<LocaleWeekday> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.firstDayOfWeek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstDayOfWeek", set))]
    pub fn set_first_day_of_week(&mut self, value: Option<LocaleWeekday>) {
        let _ = value;
        match self.absent {}
    }
}

impl LocaleComponents {
    /// `Foundation.Locale.Components.hourCycle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hourCycle"))]
    pub fn hour_cycle(&self) -> Option<LocaleHourCycle> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.hourCycle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hourCycle", set))]
    pub fn set_hour_cycle(&mut self, value: Option<LocaleHourCycle>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.measurementSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementSystem"))]
    pub fn measurement_system(&self) -> Option<LocaleMeasurementSystem> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.measurementSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementSystem", set))]
    pub fn set_measurement_system(&mut self, value: Option<&LocaleMeasurementSystem>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> Option<LocaleRegion> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region", set))]
    pub fn set_region(&mut self, value: Option<&LocaleRegion>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.subdivision`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subdivision"))]
    pub fn subdivision(&self) -> Option<LocaleSubdivision> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.subdivision`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subdivision", set))]
    pub fn set_subdivision(&mut self, value: Option<&LocaleSubdivision>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&mut self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }
}

impl LocaleComponents {
    /// `Foundation.Locale.Components.variant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variant"))]
    pub fn variant(&self) -> Option<LocaleVariant> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Components.variant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "variant", set))]
    pub fn set_variant(&mut self, value: Option<&LocaleVariant>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Components.init(languageCode:script:languageRegion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:languageRegion:)")
    )]
    pub fn with_language_code_script_language_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        language_region: Option<&LocaleRegion>,
    ) -> LocaleComponents {
        let _ = (language_code, script, language_region);
        platform.never()
    }

    /// `Foundation.Locale.Components.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Components.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> LocaleComponents {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Components.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: &Locale) -> LocaleComponents {
        let _ = locale;
        platform.never()
    }
}

/// `Foundation.Locale.Currency`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Currency")
)]
pub struct LocaleCurrency {
    pub(crate) absent: Absent,
}

impl Clone for LocaleCurrency {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
