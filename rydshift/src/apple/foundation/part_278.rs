// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UnitInformationStorage {
    /// `Foundation.UnitInformationStorage.zebibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zebibytes"))]
    pub fn zebibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.exbibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exbibytes"))]
    pub fn exbibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.pebibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pebibytes"))]
    pub fn pebibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.tebibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tebibytes"))]
    pub fn tebibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.gibibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gibibytes"))]
    pub fn gibibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.mebibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mebibytes"))]
    pub fn mebibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.kibibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kibibytes"))]
    pub fn kibibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.yobibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yobibits"))]
    pub fn yobibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.zebibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zebibits"))]
    pub fn zebibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.exbibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exbibits"))]
    pub fn exbibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }
}

impl UnitInformationStorage {
    /// `Foundation.UnitInformationStorage.pebibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pebibits"))]
    pub fn pebibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.tebibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tebibits"))]
    pub fn tebibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.gibibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gibibits"))]
    pub fn gibibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.mebibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mebibits"))]
    pub fn mebibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.kibibits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kibibits"))]
    pub fn kibibits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitInformationStorage {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitInformationStorage {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitInformationStorage {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitInformationStorage> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitLength`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitLength"))]
pub struct UnitLength {
    pub(crate) absent: Absent,
}

impl Clone for UnitLength {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitLength {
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

    /// The value, where `object` is a `Foundation.UnitLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitLength> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitLength) -> bool {
        let _ = other;
        match self.absent {}
    }
}
