// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsFileVersion {
    /// `Foundation.NSFileVersion.modificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modificationDate"))]
    pub fn modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.persistentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "persistentIdentifier"))]
    pub fn persistent_identifier(&self) -> AnyNsCoding {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.isConflict`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isConflict"))]
    pub fn is_conflict(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.isResolved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResolved"))]
    pub fn is_resolved(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileVersion.isResolved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResolved", set))]
    pub fn set_is_resolved(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.isDiscardable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDiscardable", available = "macOS 15.0")
    )]
    pub fn is_discardable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileVersion.isDiscardable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDiscardable", set, available = "macOS 15.0")
    )]
    pub fn set_is_discardable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.hasLocalContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasLocalContents"))]
    pub fn has_local_contents(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.hasThumbnail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasThumbnail"))]
    pub fn has_thumbnail(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.replaceItem(at:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceItem(at:options:)", throws)
    )]
    pub fn replace_item(
        &self,
        url: &Url,
        options: NsFileVersionReplacingOptions,
    ) -> Result<Url, Error> {
        let _ = (url, options);
        match self.absent {}
    }
}

impl NsFileVersion {
    /// `Foundation.NSFileVersion.remove()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove()", throws))]
    pub fn remove(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `Foundation.NSFileVersion.removeOtherVersionsOfItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeOtherVersionsOfItem(at:)", throws)
    )]
    pub fn remove_other_versions_of_item(platform: Platform, url: &Url) -> Result<(), Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSFileVersion.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileVersion {
        platform.never()
    }
}

/// `Foundation.NSFileVersion.AddingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileVersion.AddingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileVersionAddingOptions(pub usize);

impl std::ops::BitOr for NsFileVersionAddingOptions {
    type Output = NsFileVersionAddingOptions;

    fn bitor(self, other: NsFileVersionAddingOptions) -> NsFileVersionAddingOptions {
        NsFileVersionAddingOptions(self.0 | other.0)
    }
}

impl NsFileVersionAddingOptions {
    /// `Foundation.NSFileVersion.AddingOptions.byMoving`.
    pub const BY_MOVING: NsFileVersionAddingOptions = NsFileVersionAddingOptions(1);
}
