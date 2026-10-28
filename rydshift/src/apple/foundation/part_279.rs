// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitLength {
    /// `Foundation.UnitLength.megameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megameters"))]
    pub fn megameters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.kilometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilometers"))]
    pub fn kilometers(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.hectometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hectometers"))]
    pub fn hectometers(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.decameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decameters"))]
    pub fn decameters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.meters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "meters"))]
    pub fn meters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.decimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimeters"))]
    pub fn decimeters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.centimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centimeters"))]
    pub fn centimeters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.millimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "millimeters"))]
    pub fn millimeters(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.micrometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "micrometers"))]
    pub fn micrometers(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.nanometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nanometers"))]
    pub fn nanometers(platform: Platform) -> UnitLength {
        platform.never()
    }
}

impl UnitLength {
    /// `Foundation.UnitLength.picometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picometers"))]
    pub fn picometers(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.inches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inches"))]
    pub fn inches(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.feet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "feet"))]
    pub fn feet(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.yards`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yards"))]
    pub fn yards(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.miles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "miles"))]
    pub fn miles(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.scandinavianMiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scandinavianMiles"))]
    pub fn scandinavian_miles(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.lightyears`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lightyears"))]
    pub fn lightyears(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.nauticalMiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nauticalMiles"))]
    pub fn nautical_miles(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.fathoms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fathoms"))]
    pub fn fathoms(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.furlongs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "furlongs"))]
    pub fn furlongs(platform: Platform) -> UnitLength {
        platform.never()
    }
}

impl UnitLength {
    /// `Foundation.UnitLength.astronomicalUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "astronomicalUnits"))]
    pub fn astronomical_units(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.parsecs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "parsecs"))]
    pub fn parsecs(platform: Platform) -> UnitLength {
        platform.never()
    }

    /// `Foundation.UnitLength.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitLength {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitLength.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitLength {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitLength.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitLength {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitLength.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitLength> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitMass`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitMass"))]
pub struct UnitMass {
    pub(crate) absent: Absent,
}

impl Clone for UnitMass {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitMass {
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

    /// The value, where `object` is a `Foundation.UnitMass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitMass> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitMass) -> bool {
        let _ = other;
        match self.absent {}
    }
}
