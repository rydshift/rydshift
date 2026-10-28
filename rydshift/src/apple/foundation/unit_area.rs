// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitArea`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitArea"))]
pub struct UnitArea {
    absent: Absent,
}

impl Clone for UnitArea {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitArea {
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

    /// The value, where `object` is a `Foundation.UnitArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitArea> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitArea) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitArea {
    /// `Foundation.UnitArea.squareMegameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareMegameters"))]
    pub fn square_megameters(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareKilometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareKilometers"))]
    pub fn square_kilometers(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareMeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareMeters"))]
    pub fn square_meters(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareCentimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareCentimeters"))]
    pub fn square_centimeters(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareMillimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareMillimeters"))]
    pub fn square_millimeters(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareMicrometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareMicrometers"))]
    pub fn square_micrometers(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareNanometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareNanometers"))]
    pub fn square_nanometers(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareInches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareInches"))]
    pub fn square_inches(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareFeet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareFeet"))]
    pub fn square_feet(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.squareYards`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareYards"))]
    pub fn square_yards(platform: Platform) -> UnitArea {
        platform.never()
    }
}

impl UnitArea {
    /// `Foundation.UnitArea.squareMiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareMiles"))]
    pub fn square_miles(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.acres`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "acres"))]
    pub fn acres(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.ares`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ares"))]
    pub fn ares(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.hectares`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hectares"))]
    pub fn hectares(platform: Platform) -> UnitArea {
        platform.never()
    }

    /// `Foundation.UnitArea.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitArea {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitArea.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitArea {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitArea.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitArea {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitArea.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitArea> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitConcentrationMass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitConcentrationMass")
)]
pub struct UnitConcentrationMass {
    absent: Absent,
}

impl Clone for UnitConcentrationMass {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitConcentrationMass {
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

    /// The value, where `object` is a `Foundation.UnitConcentrationMass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitConcentrationMass> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitConcentrationMass) -> bool {
        let _ = other;
        match self.absent {}
    }
}
