// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitIlluminance`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitIlluminance"))]
pub struct UnitIlluminance {
    pub(crate) absent: Absent,
}

impl Clone for UnitIlluminance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitIlluminance {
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

    /// The value, where `object` is a `Foundation.UnitIlluminance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitIlluminance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitIlluminance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitIlluminance {
    /// `Foundation.UnitIlluminance.lux`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lux"))]
    pub fn lux(platform: Platform) -> UnitIlluminance {
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitIlluminance {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitIlluminance {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitIlluminance {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitIlluminance> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.UnitIlluminance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UnitIlluminance {
        platform.never()
    }
}

/// `Foundation.UnitInformationStorage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.UnitInformationStorage")
)]
pub struct UnitInformationStorage {
    pub(crate) absent: Absent,
}

impl Clone for UnitInformationStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitInformationStorage {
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

    /// The value, where `object` is a `Foundation.UnitInformationStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitInformationStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitInformationStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitInformationStorage {
    /// `Foundation.UnitInformationStorage.bytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bytes"))]
    pub fn bytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.bits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bits"))]
    pub fn bits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.nibbles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nibbles"))]
    pub fn nibbles(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.yottabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yottabytes"))]
    pub fn yottabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.zettabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zettabytes"))]
    pub fn zettabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.exabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exabytes"))]
    pub fn exabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.petabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "petabytes"))]
    pub fn petabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.terabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "terabytes"))]
    pub fn terabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.gigabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gigabytes"))]
    pub fn gigabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.megabytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megabytes"))]
    pub fn megabytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }
}
