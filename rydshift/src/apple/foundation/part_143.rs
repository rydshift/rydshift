// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDictionary {
    /// `Foundation.NSDictionary.fileGroupOwnerAccountName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileGroupOwnerAccountName()"))]
    pub fn file_group_owner_account_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileSystemNumber()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileSystemNumber()"))]
    pub fn file_system_number(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileSystemFileNumber()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileSystemFileNumber()"))]
    pub fn file_system_file_number(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileExtensionHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileExtensionHidden()"))]
    pub fn file_extension_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileIsImmutable()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileIsImmutable()"))]
    pub fn file_is_immutable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileIsAppendOnly()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileIsAppendOnly()"))]
    pub fn file_is_append_only(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileCreationDate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileCreationDate()"))]
    pub fn file_creation_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileOwnerAccountID()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileOwnerAccountID()"))]
    pub fn file_owner_account_id(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.fileGroupOwnerAccountID()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileGroupOwnerAccountID()"))]
    pub fn file_group_owner_account_id(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSDictionary.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsDictionary {
    /// `Foundation.NSDictionary.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSDictionary.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDictionary.Iterator")
)]
pub struct NsDictionaryIterator {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryIterator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryIterator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any Foundation.NSDiscardableContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSDiscardableContent")
)]
pub struct AnyNsDiscardableContent {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDiscardableContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDiscardableContent {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDiscardableContent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSDistributedLock`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSDistributedLock",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsDistributedLock {
    pub(crate) absent: Absent,
}

impl Clone for NsDistributedLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDistributedLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDistributedLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDistributedLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDistributedLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDistributedLock {
    /// `Foundation.NSDistributedLock.init(path:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(path:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_path(platform: Platform, path: &str) -> Option<NsDistributedLock> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSDistributedLock.try()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "try()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.unlock()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unlock()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn unlock(&self) {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.break()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "break()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn break_(&self) {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.lockDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lockDate", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn lock_date(&self) -> Date {
        match self.absent {}
    }
}
