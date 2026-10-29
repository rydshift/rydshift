// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitFrequency {
    /// `Foundation.UnitFrequency.terahertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "terahertz"))]
    pub fn terahertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.gigahertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gigahertz"))]
    pub fn gigahertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.megahertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megahertz"))]
    pub fn megahertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.kilohertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilohertz"))]
    pub fn kilohertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.hertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hertz"))]
    pub fn hertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.millihertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "millihertz"))]
    pub fn millihertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.microhertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microhertz"))]
    pub fn microhertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.nanohertz`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nanohertz"))]
    pub fn nanohertz(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.framesPerSecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "framesPerSecond"))]
    pub fn frames_per_second(platform: Platform) -> UnitFrequency {
        platform.never()
    }

    /// `Foundation.UnitFrequency.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitFrequency {
        let _ = for_locale;
        platform.never()
    }
}

impl UnitFrequency {
    /// `Foundation.UnitFrequency.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitFrequency {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitFrequency.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitFrequency {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitFrequency.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitFrequency> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitFrequency.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitFrequency {
        platform.never()
    }
}

/// `Foundation.UnitFuelEfficiency`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitFuelEfficiency")
)]
pub struct UnitFuelEfficiency {
    pub(crate) absent: Absent,
}

impl Clone for UnitFuelEfficiency {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitFuelEfficiency {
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

    /// The value, where `object` is a `Foundation.UnitFuelEfficiency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitFuelEfficiency> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitFuelEfficiency) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitFuelEfficiency {
    /// `Foundation.UnitFuelEfficiency.litersPer100Kilometers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "litersPer100Kilometers")
    )]
    pub fn liters_per100_kilometers(platform: Platform) -> UnitFuelEfficiency {
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.milesPerImperialGallon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "milesPerImperialGallon")
    )]
    pub fn miles_per_imperial_gallon(platform: Platform) -> UnitFuelEfficiency {
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.milesPerGallon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milesPerGallon"))]
    pub fn miles_per_gallon(platform: Platform) -> UnitFuelEfficiency {
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitFuelEfficiency {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitFuelEfficiency {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitFuelEfficiency {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitFuelEfficiency> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitFuelEfficiency.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitFuelEfficiency {
        platform.never()
    }
}
