// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitEnergy`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitEnergy"))]
pub struct UnitEnergy {
    pub(crate) absent: Absent,
}

impl Clone for UnitEnergy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitEnergy {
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

    /// The value, where `object` is a `Foundation.UnitEnergy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitEnergy> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitEnergy) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitEnergy {
    /// `Foundation.UnitEnergy.kilojoules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilojoules"))]
    pub fn kilojoules(platform: Platform) -> UnitEnergy {
        platform.never()
    }

    /// `Foundation.UnitEnergy.joules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "joules"))]
    pub fn joules(platform: Platform) -> UnitEnergy {
        platform.never()
    }

    /// `Foundation.UnitEnergy.kilocalories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilocalories"))]
    pub fn kilocalories(platform: Platform) -> UnitEnergy {
        platform.never()
    }

    /// `Foundation.UnitEnergy.calories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "calories"))]
    pub fn calories(platform: Platform) -> UnitEnergy {
        platform.never()
    }

    /// `Foundation.UnitEnergy.kilowattHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilowattHours"))]
    pub fn kilowatt_hours(platform: Platform) -> UnitEnergy {
        platform.never()
    }

    /// `Foundation.UnitEnergy.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitEnergy {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitEnergy.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitEnergy {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitEnergy.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitEnergy {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitEnergy.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitEnergy> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitEnergy.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitEnergy {
        platform.never()
    }
}

/// `Foundation.UnitFrequency`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitFrequency"))]
pub struct UnitFrequency {
    pub(crate) absent: Absent,
}

impl Clone for UnitFrequency {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitFrequency {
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

    /// The value, where `object` is a `Foundation.UnitFrequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitFrequency> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitFrequency) -> bool {
        let _ = other;
        match self.absent {}
    }
}
