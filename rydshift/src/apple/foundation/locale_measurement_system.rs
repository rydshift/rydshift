// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.Locale.Region`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Locale.Region"))]
pub struct LocaleRegion {
    pub(crate) absent: Absent,
}

impl Clone for LocaleRegion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
