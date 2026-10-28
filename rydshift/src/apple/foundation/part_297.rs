// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitVolume {
    /// `Foundation.UnitVolume.cubicMillimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicMillimeters"))]
    pub fn cubic_millimeters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicInches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicInches"))]
    pub fn cubic_inches(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicFeet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicFeet"))]
    pub fn cubic_feet(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicYards`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicYards"))]
    pub fn cubic_yards(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicMiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicMiles"))]
    pub fn cubic_miles(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.acreFeet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "acreFeet"))]
    pub fn acre_feet(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.bushels`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bushels"))]
    pub fn bushels(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.teaspoons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "teaspoons"))]
    pub fn teaspoons(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.tablespoons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tablespoons"))]
    pub fn tablespoons(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.fluidOunces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fluidOunces"))]
    pub fn fluid_ounces(platform: Platform) -> UnitVolume {
        platform.never()
    }
}

impl UnitVolume {
    /// `Foundation.UnitVolume.cups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cups"))]
    pub fn cups(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.pints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pints"))]
    pub fn pints(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.quarts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quarts"))]
    pub fn quarts(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.gallons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gallons"))]
    pub fn gallons(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialTeaspoons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imperialTeaspoons"))]
    pub fn imperial_teaspoons(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialTablespoons`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imperialTablespoons")
    )]
    pub fn imperial_tablespoons(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialFluidOunces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imperialFluidOunces")
    )]
    pub fn imperial_fluid_ounces(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialPints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imperialPints"))]
    pub fn imperial_pints(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialQuarts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imperialQuarts"))]
    pub fn imperial_quarts(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.imperialGallons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imperialGallons"))]
    pub fn imperial_gallons(platform: Platform) -> UnitVolume {
        platform.never()
    }
}

impl UnitVolume {
    /// `Foundation.UnitVolume.metricCups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "metricCups"))]
    pub fn metric_cups(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitVolume {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitVolume.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitVolume {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitVolume.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitVolume {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitVolume.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitVolume> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.URL`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URL"))]
pub struct Url {
    pub(crate) absent: Absent,
}

impl Clone for Url {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
