// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitAcceleration`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitAcceleration"))]
pub struct UnitAcceleration {
    absent: Absent,
}

impl Clone for UnitAcceleration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitAcceleration {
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

    /// The value, where `object` is a `Foundation.UnitAcceleration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitAcceleration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitAcceleration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitAcceleration {
    /// `Foundation.UnitAcceleration.metersPerSecondSquared`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "metersPerSecondSquared")
    )]
    pub fn meters_per_second_squared(platform: Platform) -> UnitAcceleration {
        platform.never()
    }

    /// `Foundation.UnitAcceleration.gravity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gravity"))]
    pub fn gravity(platform: Platform) -> UnitAcceleration {
        platform.never()
    }

    /// `Foundation.UnitAcceleration.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitAcceleration {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitAcceleration.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitAcceleration {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitAcceleration.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitAcceleration {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitAcceleration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitAcceleration> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.UnitAngle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitAngle"))]
pub struct UnitAngle {
    absent: Absent,
}

impl Clone for UnitAngle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitAngle {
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

    /// The value, where `object` is a `Foundation.UnitAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitAngle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitAngle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitAngle {
    /// `Foundation.UnitAngle.degrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "degrees"))]
    pub fn degrees(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.arcMinutes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arcMinutes"))]
    pub fn arc_minutes(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.arcSeconds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arcSeconds"))]
    pub fn arc_seconds(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.radians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "radians"))]
    pub fn radians(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.gradians`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gradians"))]
    pub fn gradians(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.revolutions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "revolutions"))]
    pub fn revolutions(platform: Platform) -> UnitAngle {
        platform.never()
    }

    /// `Foundation.UnitAngle.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> UnitAngle {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.UnitAngle.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> UnitAngle {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.UnitAngle.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> UnitAngle {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.UnitAngle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UnitAngle> {
        let _ = coder;
        platform.never()
    }
}
