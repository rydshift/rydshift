// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitMass {
    /// `Foundation.UnitMass.kilograms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilograms"))]
    pub fn kilograms(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.grams`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "grams"))]
    pub fn grams(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.decigrams`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decigrams"))]
    pub fn decigrams(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.centigrams`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centigrams"))]
    pub fn centigrams(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.milligrams`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milligrams"))]
    pub fn milligrams(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.micrograms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "micrograms"))]
    pub fn micrograms(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.nanograms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nanograms"))]
    pub fn nanograms(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.picograms`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picograms"))]
    pub fn picograms(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.ounces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ounces"))]
    pub fn ounces(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.pounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pounds"))]
    pub fn pounds(platform: Platform) -> UnitMass {
        platform.never()
    }
}

impl UnitMass {
    /// `Foundation.UnitMass.stones`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stones"))]
    pub fn stones(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.metricTons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "metricTons"))]
    pub fn metric_tons(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.shortTons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shortTons"))]
    pub fn short_tons(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.carats`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "carats"))]
    pub fn carats(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.ouncesTroy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ouncesTroy"))]
    pub fn ounces_troy(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.slugs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slugs"))]
    pub fn slugs(platform: Platform) -> UnitMass {
        platform.never()
    }

    /// `Foundation.UnitMass.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitMass {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitMass.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitMass {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitMass.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitMass {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitMass.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitMass> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitPower`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitPower"))]
pub struct UnitPower {
    pub(crate) absent: Absent,
}

impl Clone for UnitPower {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitPower {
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

    /// The value, where `object` is a `Foundation.UnitPower`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitPower> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitPower) -> bool {
        let _ = other;
        match self.absent {}
    }
}
