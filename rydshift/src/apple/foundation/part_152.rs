// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsFileVersion {
    /// `Foundation.NSFileVersion.currentVersionOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "currentVersionOfItem(at:)")
    )]
    pub fn current_version_of_item(platform: Platform, url: &Url) -> Option<NsFileVersion> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSFileVersion.otherVersionsOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "otherVersionsOfItem(at:)")
    )]
    pub fn other_versions_of_item(platform: Platform, url: &Url) -> Option<Vec<NsFileVersion>> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSFileVersion.unresolvedConflictVersionsOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "unresolvedConflictVersionsOfItem(at:)")
    )]
    pub fn unresolved_conflict_versions_of_item(
        platform: Platform,
        url: &Url,
    ) -> Option<Vec<NsFileVersion>> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSFileVersion.version(itemAt:forPersistentIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "version(itemAt:forPersistentIdentifier:)")
    )]
    pub fn version(
        platform: Platform,
        url: &Url,
        persistent_identifier: &NsObject,
    ) -> Option<NsFileVersion> {
        let _ = (url, persistent_identifier);
        platform.never()
    }

    /// `Foundation.NSFileVersion.addOfItem(at:withContentsOf:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "addOfItem(at:withContentsOf:options:)",
            throws,
            available = "macOS 15.0"
        )
    )]
    pub fn add_of_item(
        platform: Platform,
        url: &Url,
        contents_url: &Url,
        options: NsFileVersionAddingOptions,
    ) -> Result<NsFileVersion, Error> {
        let _ = (url, contents_url, options);
        platform.never()
    }

    /// `Foundation.NSFileVersion.temporaryDirectoryURLForNewVersionOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "temporaryDirectoryURLForNewVersionOfItem(at:)",
            available = "macOS 15.0"
        )
    )]
    pub fn temporary_directory_url_for_new_version_of_item(platform: Platform, url: &Url) -> Url {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSFileVersion.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.localizedNameOfSavingComputer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedNameOfSavingComputer")
    )]
    pub fn localized_name_of_saving_computer(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.originatorNameComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originatorNameComponents"))]
    pub fn originator_name_components(&self) -> Option<PersonNameComponents> {
        match self.absent {}
    }
}
