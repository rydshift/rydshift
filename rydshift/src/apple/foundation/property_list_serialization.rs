// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.PropertyListSerialization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.PropertyListSerialization")
)]
pub struct PropertyListSerialization {
    pub(crate) absent: Absent,
}

impl Clone for PropertyListSerialization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PropertyListSerialization {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.PropertyListSerialization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<PropertyListSerialization> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &PropertyListSerialization) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl PropertyListSerialization {
    /// `Foundation.PropertyListSerialization.propertyList(_:isValidFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "propertyList(_:isValidFor:)")
    )]
    pub fn property_list(
        platform: Platform,
        plist: &NsObject,
        format: PropertyListSerializationPropertyListFormat,
    ) -> bool {
        let _ = (plist, format);
        platform.never()
    }

    /// `Foundation.PropertyListSerialization.data(fromPropertyList:format:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "data(fromPropertyList:format:options:)", throws)
    )]
    pub fn data(
        platform: Platform,
        plist: &NsObject,
        format: PropertyListSerializationPropertyListFormat,
        opt: isize,
    ) -> Result<Vec<u8>, Error> {
        let _ = (plist, format, opt);
        platform.never()
    }

    /// `Foundation.PropertyListSerialization.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PropertyListSerialization {
        platform.never()
    }
}

/// `Foundation.PropertyListSerialization.MutabilityOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        raw = "Foundation.PropertyListSerialization.MutabilityOptions",
        options
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PropertyListSerializationMutabilityOptions(pub usize);

impl std::ops::BitOr for PropertyListSerializationMutabilityOptions {
    type Output = PropertyListSerializationMutabilityOptions;

    fn bitor(
        self,
        other: PropertyListSerializationMutabilityOptions,
    ) -> PropertyListSerializationMutabilityOptions {
        PropertyListSerializationMutabilityOptions(self.0 | other.0)
    }
}

impl PropertyListSerializationMutabilityOptions {
    /// `Foundation.PropertyListSerialization.MutabilityOptions.mutableContainers`.
    pub const MUTABLE_CONTAINERS: PropertyListSerializationMutabilityOptions =
        PropertyListSerializationMutabilityOptions(1);

    /// `Foundation.PropertyListSerialization.MutabilityOptions.mutableContainersAndLeaves`.
    pub const MUTABLE_CONTAINERS_AND_LEAVES: PropertyListSerializationMutabilityOptions =
        PropertyListSerializationMutabilityOptions(2);
}

/// `Foundation.PropertyListSerialization.PropertyListFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.PropertyListSerialization.PropertyListFormat")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PropertyListSerializationPropertyListFormat(pub usize);

impl PropertyListSerializationPropertyListFormat {
    /// `Foundation.PropertyListSerialization.PropertyListFormat.openStep`.
    pub const OPEN_STEP: PropertyListSerializationPropertyListFormat =
        PropertyListSerializationPropertyListFormat(1);

    /// `Foundation.PropertyListSerialization.PropertyListFormat.xml`.
    pub const XML: PropertyListSerializationPropertyListFormat =
        PropertyListSerializationPropertyListFormat(100);

    /// `Foundation.PropertyListSerialization.PropertyListFormat.binary`.
    pub const BINARY: PropertyListSerializationPropertyListFormat =
        PropertyListSerializationPropertyListFormat(200);
}

/// `Foundation.QualityOfService`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.QualityOfService"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct QualityOfService(pub isize);

impl QualityOfService {
    /// `Foundation.QualityOfService.userInteractive`.
    pub const USER_INTERACTIVE: QualityOfService = QualityOfService(33);

    /// `Foundation.QualityOfService.userInitiated`.
    pub const USER_INITIATED: QualityOfService = QualityOfService(25);

    /// `Foundation.QualityOfService.utility`.
    pub const UTILITY: QualityOfService = QualityOfService(17);

    /// `Foundation.QualityOfService.background`.
    pub const BACKGROUND: QualityOfService = QualityOfService(9);

    /// `Foundation.QualityOfService.default`.
    pub const DEFAULT: QualityOfService = QualityOfService(-1);
}

/// `Foundation.RelativeDateTimeFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.RelativeDateTimeFormatter")
)]
pub struct RelativeDateTimeFormatter {
    pub(crate) absent: Absent,
}

impl Clone for RelativeDateTimeFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RelativeDateTimeFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.RelativeDateTimeFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<RelativeDateTimeFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &RelativeDateTimeFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
