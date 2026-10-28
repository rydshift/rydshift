// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitElectricCharge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitElectricCharge")
)]
pub struct UnitElectricCharge {
    pub(crate) absent: Absent,
}

impl Clone for UnitElectricCharge {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitElectricCharge {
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

    /// The value, where `object` is a `Foundation.UnitElectricCharge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitElectricCharge> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitElectricCharge) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitElectricCharge {
    /// `Foundation.UnitElectricCharge.coulombs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coulombs"))]
    pub fn coulombs(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.megaampereHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megaampereHours"))]
    pub fn megaampere_hours(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.kiloampereHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kiloampereHours"))]
    pub fn kiloampere_hours(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.ampereHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ampereHours"))]
    pub fn ampere_hours(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.milliampereHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliampereHours"))]
    pub fn milliampere_hours(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.microampereHours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microampereHours"))]
    pub fn microampere_hours(platform: Platform) -> UnitElectricCharge {
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitElectricCharge {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitElectricCharge {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitElectricCharge {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitElectricCharge.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitElectricCharge> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitElectricCurrent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitElectricCurrent")
)]
pub struct UnitElectricCurrent {
    pub(crate) absent: Absent,
}

impl Clone for UnitElectricCurrent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitElectricCurrent {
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

    /// The value, where `object` is a `Foundation.UnitElectricCurrent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitElectricCurrent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitElectricCurrent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
