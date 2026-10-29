// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.UnitVolume`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitVolume"))]
pub struct UnitVolume {
    pub(crate) absent: Absent,
}

impl Clone for UnitVolume {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitVolume {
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

    /// The value, where `object` is a `Foundation.UnitVolume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitVolume> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitVolume) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UnitVolume {
    /// `Foundation.UnitVolume.megaliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megaliters"))]
    pub fn megaliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.kiloliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kiloliters"))]
    pub fn kiloliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.liters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "liters"))]
    pub fn liters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.deciliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deciliters"))]
    pub fn deciliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.centiliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centiliters"))]
    pub fn centiliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.milliliters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "milliliters"))]
    pub fn milliliters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicKilometers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicKilometers"))]
    pub fn cubic_kilometers(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicMeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicMeters"))]
    pub fn cubic_meters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicDecimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicDecimeters"))]
    pub fn cubic_decimeters(platform: Platform) -> UnitVolume {
        platform.never()
    }

    /// `Foundation.UnitVolume.cubicCentimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cubicCentimeters"))]
    pub fn cubic_centimeters(platform: Platform) -> UnitVolume {
        platform.never()
    }
}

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
