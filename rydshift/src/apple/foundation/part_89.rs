// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleLanguageComponents {
    /// `Foundation.Locale.Language.Components.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> Option<LocaleLanguageCode> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode", set))]
    pub fn set_language_code(&mut self, value: Option<&LocaleLanguageCode>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.script`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "script"))]
    pub fn script(&self) -> Option<LocaleScript> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.script`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "script", set))]
    pub fn set_script(&mut self, value: Option<&LocaleScript>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region"))]
    pub fn region(&self) -> Option<LocaleRegion> {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Language.Components.region`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "region", set))]
    pub fn set_region(&mut self, value: Option<&LocaleRegion>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.init(languageCode:script:region:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(languageCode:script:region:)")
    )]
    pub fn with_language_code_script_region(
        platform: Platform,
        language_code: Option<&LocaleLanguageCode>,
        script: Option<&LocaleScript>,
        region: Option<&LocaleRegion>,
    ) -> LocaleLanguageComponents {
        let _ = (language_code, script, region);
        platform.never()
    }

    /// `Foundation.Locale.Language.Components.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Language.Components.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: &str) -> LocaleLanguageComponents {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Language.Components.init(language:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(language:)"))]
    pub fn with_language(
        platform: Platform,
        language: &LocaleLanguage,
    ) -> LocaleLanguageComponents {
        let _ = language;
        platform.never()
    }
}

/// `Foundation.Locale.MeasurementSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.MeasurementSystem")
)]
pub struct LocaleMeasurementSystem {
    pub(crate) absent: Absent,
}

impl Clone for LocaleMeasurementSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleMeasurementSystem {
    /// `Foundation.Locale.MeasurementSystem.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleMeasurementSystem {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.MeasurementSystem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.MeasurementSystem.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.MeasurementSystem.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleMeasurementSystem {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.metric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "metric"))]
    pub fn metric(platform: Platform) -> LocaleMeasurementSystem {
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.us`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "us"))]
    pub fn us(platform: Platform) -> LocaleMeasurementSystem {
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.uk`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uk"))]
    pub fn uk(platform: Platform) -> LocaleMeasurementSystem {
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.measurementSystems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "measurementSystems"))]
    pub fn measurement_systems(platform: Platform) -> Vec<LocaleMeasurementSystem> {
        platform.never()
    }

    /// `Foundation.Locale.MeasurementSystem.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Locale.NumberingSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.NumberingSystem")
)]
pub struct LocaleNumberingSystem {
    pub(crate) absent: Absent,
}

impl Clone for LocaleNumberingSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleNumberingSystem {
    /// `Foundation.Locale.NumberingSystem.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleNumberingSystem {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.NumberingSystem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.NumberingSystem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.NumberingSystem.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.NumberingSystem.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleNumberingSystem {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.NumberingSystem.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.NumberingSystem.availableNumberingSystems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableNumberingSystems")
    )]
    pub fn available_numbering_systems(platform: Platform) -> Vec<LocaleNumberingSystem> {
        platform.never()
    }
}
