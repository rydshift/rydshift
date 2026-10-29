// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitConcentrationMass {
    /// `Foundation.UnitConcentrationMass.gramsPerLiter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gramsPerLiter"))]
    pub fn grams_per_liter(platform: Platform) -> UnitConcentrationMass {
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.milligramsPerDeciliter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "milligramsPerDeciliter")
    )]
    pub fn milligrams_per_deciliter(platform: Platform) -> UnitConcentrationMass {
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.millimolesPerLiter(withGramsPerMole:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "millimolesPerLiter(withGramsPerMole:)")
    )]
    pub fn millimoles_per_liter(platform: Platform, grams_per_mole: f64) -> UnitConcentrationMass {
        let _ = grams_per_mole;
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitConcentrationMass {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitConcentrationMass {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitConcentrationMass {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitConcentrationMass.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitConcentrationMass> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitConverter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitConverter"))]
pub struct UnitConverter {
    pub(crate) absent: Absent,
}

impl Clone for UnitConverter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitConverter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UnitConverter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitConverter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitConverter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitConverter {
    /// `Foundation.UnitConverter.baseUnitValue(fromValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baseUnitValue(fromValue:)"))]
    pub fn base_unit_value(&self, value: f64) -> f64 {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.UnitConverter.value(fromBaseUnitValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(fromBaseUnitValue:)"))]
    pub fn value(&self, base_unit_value: f64) -> f64 {
        let _ = base_unit_value;
        match self.absent {}
    }

    /// `Foundation.UnitConverter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitConverter {
        platform.never()
    }
}

/// `Foundation.UnitConverterLinear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitConverterLinear")
)]
pub struct UnitConverterLinear {
    pub(crate) absent: Absent,
}

impl Clone for UnitConverterLinear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitConverterLinear {
    /// The value as a `Foundation.UnitConverter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_unit_converter(&self) -> UnitConverter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UnitConverterLinear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitConverterLinear> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitConverterLinear) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitConverterLinear {
    /// `Foundation.UnitConverterLinear.coefficient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "coefficient"))]
    pub fn coefficient(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.UnitConverterLinear.constant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constant"))]
    pub fn constant(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.UnitConverterLinear.init(coefficient:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coefficient:)"))]
    pub fn with_coefficient(platform: Platform, coefficient: f64) -> UnitConverterLinear {
        let _ = coefficient;
        platform.never()
    }

    /// `Foundation.UnitConverterLinear.init(coefficient:constant:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coefficient:constant:)"))]
    pub fn with_coefficient_constant(
        platform: Platform,
        coefficient: f64,
        constant: f64,
    ) -> UnitConverterLinear {
        let _ = (coefficient, constant);
        platform.never()
    }

    /// `Foundation.UnitConverterLinear.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitConverterLinear> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitConverterLinear.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitConverterLinear {
        platform.never()
    }

    /// `Foundation.UnitConverterLinear.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.UnitConverterLinear.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
