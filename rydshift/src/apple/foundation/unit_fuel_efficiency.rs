// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `Foundation.UnitIlluminance`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitIlluminance"))]
pub struct UnitIlluminance {
    pub(crate) absent: Absent,
}

impl Clone for UnitIlluminance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitIlluminance {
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

    /// The value, where `object` is a `Foundation.UnitIlluminance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitIlluminance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitIlluminance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitIlluminance {
    /// `Foundation.UnitIlluminance.lux`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lux"))]
    pub fn lux(platform: Platform) -> UnitIlluminance {
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitIlluminance {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitIlluminance {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitIlluminance {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitIlluminance> {
        let _ = coder;
        platform.never()
    }
}
