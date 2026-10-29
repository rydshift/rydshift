// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitSpeed`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitSpeed"))]
pub struct UnitSpeed {
    pub(crate) absent: Absent,
}

impl Clone for UnitSpeed {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitSpeed {
    /// The value as a `Foundation.Dimension`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_dimension(&self) -> Dimension {
        match self.absent {}
    }

    /// The value as a `Foundation.Unit`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_unit(&self) -> Unit {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UnitSpeed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitSpeed> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitSpeed) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitSpeed {
    /// `Foundation.UnitSpeed.metersPerSecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "metersPerSecond"))]
    pub fn meters_per_second(platform: Platform) -> UnitSpeed {
        platform.never()
    }

    /// `Foundation.UnitSpeed.kilometersPerHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilometersPerHour"))]
    pub fn kilometers_per_hour(platform: Platform) -> UnitSpeed {
        platform.never()
    }

    /// `Foundation.UnitSpeed.milesPerHour`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milesPerHour"))]
    pub fn miles_per_hour(platform: Platform) -> UnitSpeed {
        platform.never()
    }

    /// `Foundation.UnitSpeed.knots`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "knots"))]
    pub fn knots(platform: Platform) -> UnitSpeed {
        platform.never()
    }

    /// `Foundation.UnitSpeed.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitSpeed {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitSpeed.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitSpeed {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitSpeed.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitSpeed {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitSpeed.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitSpeed> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitSpeed.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitSpeed {
        platform.never()
    }
}

/// `Foundation.UnitTemperature`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitTemperature"))]
pub struct UnitTemperature {
    pub(crate) absent: Absent,
}

impl Clone for UnitTemperature {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitTemperature {
    /// The value as a `Foundation.Dimension`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_dimension(&self) -> Dimension {
        match self.absent {}
    }

    /// The value as a `Foundation.Unit`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_unit(&self) -> Unit {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UnitTemperature`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitTemperature> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitTemperature) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitTemperature {
    /// `Foundation.UnitTemperature.kelvin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kelvin"))]
    pub fn kelvin(platform: Platform) -> UnitTemperature {
        platform.never()
    }

    /// `Foundation.UnitTemperature.celsius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "celsius"))]
    pub fn celsius(platform: Platform) -> UnitTemperature {
        platform.never()
    }

    /// `Foundation.UnitTemperature.fahrenheit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fahrenheit"))]
    pub fn fahrenheit(platform: Platform) -> UnitTemperature {
        platform.never()
    }

    /// `Foundation.UnitTemperature.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitTemperature {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitTemperature.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitTemperature {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitTemperature.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitTemperature {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitTemperature.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitTemperature> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitTemperature.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitTemperature {
        platform.never()
    }
}
