// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSFileCoordinator.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileCoordinator.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileCoordinatorWritingOptions(pub usize);

impl NsFileCoordinatorWritingOptions {
    /// `Foundation.NSFileCoordinator.WritingOptions.forDeleting`.
    pub const FOR_DELETING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(1);

    /// `Foundation.NSFileCoordinator.WritingOptions.forMoving`.
    pub const FOR_MOVING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(2);

    /// `Foundation.NSFileCoordinator.WritingOptions.forMerging`.
    pub const FOR_MERGING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(4);

    /// `Foundation.NSFileCoordinator.WritingOptions.forReplacing`.
    pub const FOR_REPLACING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(8);

    /// `Foundation.NSFileCoordinator.WritingOptions.contentIndependentMetadataOnly`.
    pub const CONTENT_INDEPENDENT_METADATA_ONLY: NsFileCoordinatorWritingOptions =
        NsFileCoordinatorWritingOptions(16);
}

impl std::ops::BitOr for NsFileCoordinatorWritingOptions {
    type Output = NsFileCoordinatorWritingOptions;

    fn bitor(self, other: NsFileCoordinatorWritingOptions) -> NsFileCoordinatorWritingOptions {
        NsFileCoordinatorWritingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSFileProviderService`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSFileProviderService")
)]
pub struct NsFileProviderService {
    pub(crate) absent: Absent,
}

impl Clone for NsFileProviderService {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileProviderService {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileProviderService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileProviderService> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileProviderService) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFileProviderService {
    /// `Foundation.NSFileProviderService.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsFileProviderServiceName {
        match self.absent {}
    }

    /// `Foundation.NSFileProviderService.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileProviderService {
        platform.never()
    }
}

/// `Foundation.NSFileProviderServiceName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSFileProviderServiceName")
)]
pub struct NsFileProviderServiceName {
    pub(crate) absent: Absent,
}

impl Clone for NsFileProviderServiceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileProviderServiceName {
    /// `Foundation.NSFileProviderServiceName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsFileProviderServiceName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSFileProviderServiceName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFileProviderServiceName {
        let _ = raw_value;
        platform.never()
    }
}

/// `Foundation.NSFileSecurity`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSFileSecurity"))]
pub struct NsFileSecurity {
    pub(crate) absent: Absent,
}

impl Clone for NsFileSecurity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileSecurity {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileSecurity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileSecurity> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileSecurity) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFileSecurity {
    /// `Foundation.NSFileSecurity.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsFileSecurity> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSFileSecurity.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileSecurity {
        platform.never()
    }

    /// `Foundation.NSFileSecurity.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSFileSecurity.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSFileVersion`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSFileVersion"))]
pub struct NsFileVersion {
    pub(crate) absent: Absent,
}

impl Clone for NsFileVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileVersion {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileVersion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileVersion> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileVersion) -> bool {
        let _ = other;
        match self.absent {}
    }
}
