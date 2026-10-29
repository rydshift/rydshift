// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Expression`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Expression"))]
pub struct Expression<Input, Output> {
    pub(crate) absent: Absent,
    input: PhantomData<Input>,
    output: PhantomData<Output>,
}

impl<Input, Output> Clone for Expression<Input, Output> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.input, self.output);
        match self.absent {}
    }
}

impl<Input, Output> Expression<Input, Output> {
    /// `Foundation.Expression.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Expression.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.FileAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileAttributeKey")
)]
pub struct FileAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for FileAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileAttributeKey {
    /// `Foundation.FileAttributeKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> FileAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.FileAttributeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> FileAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.FileAttributeKey.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "type"))]
    pub fn type_(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.modificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "modificationDate"))]
    pub fn modification_date(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.referenceCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "referenceCount"))]
    pub fn reference_count(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.deviceIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceIdentifier"))]
    pub fn device_identifier(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.ownerAccountName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ownerAccountName"))]
    pub fn owner_account_name(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.groupOwnerAccountName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "groupOwnerAccountName")
    )]
    pub fn group_owner_account_name(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.posixPermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "posixPermissions"))]
    pub fn posix_permissions(platform: Platform) -> FileAttributeKey {
        platform.never()
    }
}

impl FileAttributeKey {
    /// `Foundation.FileAttributeKey.systemNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemNumber"))]
    pub fn system_number(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.systemFileNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFileNumber"))]
    pub fn system_file_number(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.extensionHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extensionHidden"))]
    pub fn extension_hidden(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.hfsCreatorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hfsCreatorCode"))]
    pub fn hfs_creator_code(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.hfsTypeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hfsTypeCode"))]
    pub fn hfs_type_code(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.immutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "immutable"))]
    pub fn immutable(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.appendOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "appendOnly"))]
    pub fn append_only(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.creationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "creationDate"))]
    pub fn creation_date(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.ownerAccountID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ownerAccountID"))]
    pub fn owner_account_id(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.groupOwnerAccountID`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "groupOwnerAccountID")
    )]
    pub fn group_owner_account_id(platform: Platform) -> FileAttributeKey {
        platform.never()
    }
}

impl FileAttributeKey {
    /// `Foundation.FileAttributeKey.busy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "busy"))]
    pub fn busy(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.protectionKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "protectionKey"))]
    pub fn protection_key(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.systemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemSize"))]
    pub fn system_size(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.systemFreeSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFreeSize"))]
    pub fn system_free_size(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.systemNodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemNodes"))]
    pub fn system_nodes(platform: Platform) -> FileAttributeKey {
        platform.never()
    }

    /// `Foundation.FileAttributeKey.systemFreeNodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFreeNodes"))]
    pub fn system_free_nodes(platform: Platform) -> FileAttributeKey {
        platform.never()
    }
}
