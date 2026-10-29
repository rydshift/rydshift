// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UnitInformationStorage {
    /// `Foundation.UnitInformationStorage.kilobytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilobytes"))]
    pub fn kilobytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.yottabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yottabits"))]
    pub fn yottabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.zettabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zettabits"))]
    pub fn zettabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.exabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "exabits"))]
    pub fn exabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.petabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "petabits"))]
    pub fn petabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.terabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "terabits"))]
    pub fn terabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.gigabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gigabits"))]
    pub fn gigabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.megabits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "megabits"))]
    pub fn megabits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.kilobits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kilobits"))]
    pub fn kilobits(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }

    /// `Foundation.UnitInformationStorage.yobibytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yobibytes"))]
    pub fn yobibytes(platform: Platform) -> UnitInformationStorage {
        platform.never()
    }
}
