// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitElectricPotentialDifference {
    /// `Foundation.UnitElectricPotentialDifference.megavolts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megavolts"))]
    pub fn megavolts(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.kilovolts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilovolts"))]
    pub fn kilovolts(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.volts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "volts"))]
    pub fn volts(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.millivolts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "millivolts"))]
    pub fn millivolts(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.microvolts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microvolts"))]
    pub fn microvolts(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(
        platform: Platform,
        for_locale: &Locale,
    ) -> UnitElectricPotentialDifference {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitElectricPotentialDifference {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitElectricPotentialDifference {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        platform: Platform,
        coder: &NsCoder,
    ) -> Option<UnitElectricPotentialDifference> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitElectricPotentialDifference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitElectricPotentialDifference {
        platform.never()
    }
}

/// `Foundation.UnitElectricResistance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitElectricResistance")
)]
pub struct UnitElectricResistance {
    pub(crate) absent: Absent,
}

impl Clone for UnitElectricResistance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitElectricResistance {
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

    /// The value, where `object` is a `Foundation.UnitElectricResistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitElectricResistance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitElectricResistance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitElectricResistance {
    /// `Foundation.UnitElectricResistance.megaohms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megaohms"))]
    pub fn megaohms(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.kiloohms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kiloohms"))]
    pub fn kiloohms(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.ohms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ohms"))]
    pub fn ohms(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.milliohms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliohms"))]
    pub fn milliohms(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.microohms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microohms"))]
    pub fn microohms(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitElectricResistance {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitElectricResistance {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitElectricResistance {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitElectricResistance> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitElectricResistance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitElectricResistance {
        platform.never()
    }
}
