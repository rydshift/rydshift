// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.UnitVolume.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitVolume {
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

impl Url {
    /// `Foundation.URL.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Option<Url> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.URL.init(string:relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:relativeTo:)"))]
    pub fn with_string_relative_to(
        platform: Platform,
        string: &str,
        url: Option<&Url>,
    ) -> Option<Url> {
        let _ = (string, url);
        platform.never()
    }

    /// `Foundation.URL.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<Url> {
        let _ = (string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.URL.init(dataRepresentation:relativeTo:isAbsolute:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dataRepresentation:relativeTo:isAbsolute:)")
    )]
    pub fn with_data_representation_relative_to_is_absolute(
        platform: Platform,
        data_representation: &[u8],
        base: Option<&Url>,
        is_absolute: bool,
    ) -> Option<Url> {
        let _ = (data_representation, base, is_absolute);
        platform.never()
    }

    /// `Foundation.URL.init(resolvingAliasFileAt:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(resolvingAliasFileAt:options:)", throws)
    )]
    pub fn with_resolving_alias_file_at_options(
        platform: Platform,
        url: &Url,
        options: NsurlBookmarkResolutionOptions,
    ) -> Result<Url, Error> {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.URL.dataRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataRepresentation"))]
    pub fn data_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.URL.absoluteString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteString"))]
    pub fn absolute_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.relativeString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativeString"))]
    pub fn relative_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.baseURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseURL"))]
    pub fn base_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URL.absoluteURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteURL"))]
    pub fn absolute_url(&self) -> Url {
        match self.absent {}
    }
}
