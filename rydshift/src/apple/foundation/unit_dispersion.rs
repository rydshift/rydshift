// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitDispersion`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitDispersion"))]
pub struct UnitDispersion {
    pub(crate) absent: Absent,
}

impl Clone for UnitDispersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitDispersion {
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

    /// The value, where `object` is a `Foundation.UnitDispersion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitDispersion> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitDispersion) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitDispersion {
    /// `Foundation.UnitDispersion.partsPerMillion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "partsPerMillion"))]
    pub fn parts_per_million(platform: Platform) -> UnitDispersion {
        platform.never()
    }

    /// `Foundation.UnitDispersion.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitDispersion {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitDispersion.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitDispersion {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitDispersion.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitDispersion {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitDispersion.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitDispersion> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitDuration`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitDuration"))]
pub struct UnitDuration {
    pub(crate) absent: Absent,
}

impl Clone for UnitDuration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitDuration {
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

    /// The value, where `object` is a `Foundation.UnitDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitDuration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitDuration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitDuration {
    /// `Foundation.UnitDuration.hours`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hours"))]
    pub fn hours(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.minutes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minutes"))]
    pub fn minutes(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.seconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "seconds"))]
    pub fn seconds(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.milliseconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliseconds"))]
    pub fn milliseconds(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.microseconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "microseconds"))]
    pub fn microseconds(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.nanoseconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nanoseconds"))]
    pub fn nanoseconds(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.picoseconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picoseconds"))]
    pub fn picoseconds(platform: Platform) -> UnitDuration {
        platform.never()
    }

    /// `Foundation.UnitDuration.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitDuration {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitDuration.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitDuration {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitDuration.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitDuration {
        let _ = symbol;
        platform.never()
    }
}

impl UnitDuration {
    /// `Foundation.UnitDuration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitDuration> {
        let _ = coder;
        platform.never()
    }
}
