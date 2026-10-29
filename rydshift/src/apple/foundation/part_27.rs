// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleCollation {
    /// `Foundation.Locale.Collation.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleCollation {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Collation.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Collation.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleCollation {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Collation.searchRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "searchRules"))]
    pub fn search_rules(platform: Platform) -> LocaleCollation {
        platform.never()
    }

    /// `Foundation.Locale.Collation.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> LocaleCollation {
        platform.never()
    }

    /// `Foundation.Locale.Collation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Collation.availableCollations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableCollations")
    )]
    pub fn available_collations(platform: Platform) -> Vec<LocaleCollation> {
        platform.never()
    }

    /// `Foundation.Locale.Collation.availableCollations(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "availableCollations(for:)")
    )]
    pub fn available_collations_for(
        platform: Platform,
        language: &LocaleLanguage,
    ) -> Vec<LocaleCollation> {
        let _ = language;
        platform.never()
    }
}

/// `Foundation.Locale.Components`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.Components")
)]
pub struct LocaleComponents {
    pub(crate) absent: Absent,
}

impl Clone for LocaleComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
