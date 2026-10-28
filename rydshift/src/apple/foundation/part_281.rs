// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitPower {
    /// `Foundation.UnitPower.terawatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "terawatts"))]
    pub fn terawatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.gigawatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gigawatts"))]
    pub fn gigawatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.megawatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megawatts"))]
    pub fn megawatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.kilowatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilowatts"))]
    pub fn kilowatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.watts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "watts"))]
    pub fn watts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.milliwatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliwatts"))]
    pub fn milliwatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.microwatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microwatts"))]
    pub fn microwatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.nanowatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nanowatts"))]
    pub fn nanowatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.picowatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picowatts"))]
    pub fn picowatts(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.femtowatts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "femtowatts"))]
    pub fn femtowatts(platform: Platform) -> UnitPower {
        platform.never()
    }
}

impl UnitPower {
    /// `Foundation.UnitPower.horsepower`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horsepower"))]
    pub fn horsepower(platform: Platform) -> UnitPower {
        platform.never()
    }

    /// `Foundation.UnitPower.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitPower {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitPower.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitPower {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitPower.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitPower {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitPower.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitPower> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitPressure`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitPressure"))]
pub struct UnitPressure {
    pub(crate) absent: Absent,
}

impl Clone for UnitPressure {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitPressure {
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

    /// The value, where `object` is a `Foundation.UnitPressure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitPressure> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitPressure) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitPressure {
    /// `Foundation.UnitPressure.newtonsPerMetersSquared`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "newtonsPerMetersSquared")
    )]
    pub fn newtons_per_meters_squared(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.gigapascals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gigapascals"))]
    pub fn gigapascals(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.megapascals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megapascals"))]
    pub fn megapascals(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.kilopascals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilopascals"))]
    pub fn kilopascals(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.hectopascals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hectopascals"))]
    pub fn hectopascals(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.inchesOfMercury`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inchesOfMercury"))]
    pub fn inches_of_mercury(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.bars`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bars"))]
    pub fn bars(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.millibars`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "millibars"))]
    pub fn millibars(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.millimetersOfMercury`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "millimetersOfMercury")
    )]
    pub fn millimeters_of_mercury(platform: Platform) -> UnitPressure {
        platform.never()
    }

    /// `Foundation.UnitPressure.poundsForcePerSquareInch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "poundsForcePerSquareInch")
    )]
    pub fn pounds_force_per_square_inch(platform: Platform) -> UnitPressure {
        platform.never()
    }
}
