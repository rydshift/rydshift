// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `Foundation.UnitVolume`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitVolume"))]
pub struct UnitVolume {
    pub(crate) absent: Absent,
}

impl Clone for UnitVolume {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitVolume {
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

    /// The value, where `object` is a `Foundation.UnitVolume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitVolume> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitVolume) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitVolume {
    /// `Foundation.UnitVolume.megaliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megaliters"))]
    pub fn megaliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.kiloliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kiloliters"))]
    pub fn kiloliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.liters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "liters"))]
    pub fn liters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.deciliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deciliters"))]
    pub fn deciliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.centiliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centiliters"))]
    pub fn centiliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.milliliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliliters"))]
    pub fn milliliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicKilometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicKilometers"))]
    pub fn cubic_kilometers(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicMeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicMeters"))]
    pub fn cubic_meters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicDecimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicDecimeters"))]
    pub fn cubic_decimeters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicCentimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicCentimeters"))]
    pub fn cubic_centimeters(platform: Platform) -> UnitVolume {
        platform.never()
    }
}
