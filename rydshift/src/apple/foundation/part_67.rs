// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManagerSearchPathDirectory {
    /// `Foundation.FileManager.SearchPathDirectory.applicationDirectory`.
    pub const APPLICATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(1);

    /// `Foundation.FileManager.SearchPathDirectory.demoApplicationDirectory`.
    pub const DEMO_APPLICATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(2);

    /// `Foundation.FileManager.SearchPathDirectory.developerApplicationDirectory`.
    pub const DEVELOPER_APPLICATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(3);

    /// `Foundation.FileManager.SearchPathDirectory.adminApplicationDirectory`.
    pub const ADMIN_APPLICATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(4);

    /// `Foundation.FileManager.SearchPathDirectory.libraryDirectory`.
    pub const LIBRARY_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(5);

    /// `Foundation.FileManager.SearchPathDirectory.developerDirectory`.
    pub const DEVELOPER_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(6);

    /// `Foundation.FileManager.SearchPathDirectory.userDirectory`.
    pub const USER_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(7);

    /// `Foundation.FileManager.SearchPathDirectory.documentationDirectory`.
    pub const DOCUMENTATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(8);

    /// `Foundation.FileManager.SearchPathDirectory.documentDirectory`.
    pub const DOCUMENT_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(9);

    /// `Foundation.FileManager.SearchPathDirectory.coreServiceDirectory`.
    pub const CORE_SERVICE_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(10);

    /// `Foundation.FileManager.SearchPathDirectory.autosavedInformationDirectory`.
    pub const AUTOSAVED_INFORMATION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(11);

    /// `Foundation.FileManager.SearchPathDirectory.desktopDirectory`.
    pub const DESKTOP_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(12);

    /// `Foundation.FileManager.SearchPathDirectory.cachesDirectory`.
    pub const CACHES_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(13);

    /// `Foundation.FileManager.SearchPathDirectory.applicationSupportDirectory`.
    pub const APPLICATION_SUPPORT_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(14);

    /// `Foundation.FileManager.SearchPathDirectory.downloadsDirectory`.
    pub const DOWNLOADS_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(15);

    /// `Foundation.FileManager.SearchPathDirectory.inputMethodsDirectory`.
    pub const INPUT_METHODS_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(16);

    /// `Foundation.FileManager.SearchPathDirectory.moviesDirectory`.
    pub const MOVIES_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(17);

    /// `Foundation.FileManager.SearchPathDirectory.musicDirectory`.
    pub const MUSIC_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(18);

    /// `Foundation.FileManager.SearchPathDirectory.picturesDirectory`.
    pub const PICTURES_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(19);

    /// `Foundation.FileManager.SearchPathDirectory.printerDescriptionDirectory`.
    pub const PRINTER_DESCRIPTION_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(20);

    /// `Foundation.FileManager.SearchPathDirectory.sharedPublicDirectory`.
    pub const SHARED_PUBLIC_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(21);

    /// `Foundation.FileManager.SearchPathDirectory.preferencePanesDirectory`.
    pub const PREFERENCE_PANES_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(22);

    /// `Foundation.FileManager.SearchPathDirectory.applicationScriptsDirectory`.
    pub const APPLICATION_SCRIPTS_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(23);

    /// `Foundation.FileManager.SearchPathDirectory.itemReplacementDirectory`.
    pub const ITEM_REPLACEMENT_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(99);

    /// `Foundation.FileManager.SearchPathDirectory.allApplicationsDirectory`.
    pub const ALL_APPLICATIONS_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(100);

    /// `Foundation.FileManager.SearchPathDirectory.allLibrariesDirectory`.
    pub const ALL_LIBRARIES_DIRECTORY: FileManagerSearchPathDirectory =
        FileManagerSearchPathDirectory(101);

    /// `Foundation.FileManager.SearchPathDirectory.trashDirectory`.
    pub const TRASH_DIRECTORY: FileManagerSearchPathDirectory = FileManagerSearchPathDirectory(102);
}

/// `Foundation.FileManager.SearchPathDomainMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.SearchPathDomainMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerSearchPathDomainMask(pub usize);

impl std::ops::BitOr for FileManagerSearchPathDomainMask {
    type Output = FileManagerSearchPathDomainMask;

    fn bitor(self, other: FileManagerSearchPathDomainMask) -> FileManagerSearchPathDomainMask {
        FileManagerSearchPathDomainMask(self.0 | other.0)
    }
}

impl FileManagerSearchPathDomainMask {
    /// `Foundation.FileManager.SearchPathDomainMask.userDomainMask`.
    pub const USER_DOMAIN_MASK: FileManagerSearchPathDomainMask =
        FileManagerSearchPathDomainMask(1);

    /// `Foundation.FileManager.SearchPathDomainMask.localDomainMask`.
    pub const LOCAL_DOMAIN_MASK: FileManagerSearchPathDomainMask =
        FileManagerSearchPathDomainMask(2);

    /// `Foundation.FileManager.SearchPathDomainMask.networkDomainMask`.
    pub const NETWORK_DOMAIN_MASK: FileManagerSearchPathDomainMask =
        FileManagerSearchPathDomainMask(4);

    /// `Foundation.FileManager.SearchPathDomainMask.systemDomainMask`.
    pub const SYSTEM_DOMAIN_MASK: FileManagerSearchPathDomainMask =
        FileManagerSearchPathDomainMask(8);

    /// `Foundation.FileManager.SearchPathDomainMask.allDomainsMask`.
    pub const ALL_DOMAINS_MASK: FileManagerSearchPathDomainMask =
        FileManagerSearchPathDomainMask(65535);
}

/// `Foundation.FileManager.URLRelationship`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.URLRelationship")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerUrlRelationship(pub isize);

impl FileManagerUrlRelationship {
    /// `Foundation.FileManager.URLRelationship.contains`.
    pub const CONTAINS: FileManagerUrlRelationship = FileManagerUrlRelationship(0);

    /// `Foundation.FileManager.URLRelationship.same`.
    pub const SAME: FileManagerUrlRelationship = FileManagerUrlRelationship(1);

    /// `Foundation.FileManager.URLRelationship.other`.
    pub const OTHER: FileManagerUrlRelationship = FileManagerUrlRelationship(2);
}

/// `Foundation.FileManager.VolumeEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.VolumeEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerVolumeEnumerationOptions(pub usize);

impl std::ops::BitOr for FileManagerVolumeEnumerationOptions {
    type Output = FileManagerVolumeEnumerationOptions;

    fn bitor(
        self,
        other: FileManagerVolumeEnumerationOptions,
    ) -> FileManagerVolumeEnumerationOptions {
        FileManagerVolumeEnumerationOptions(self.0 | other.0)
    }
}

impl FileManagerVolumeEnumerationOptions {
    /// `Foundation.FileManager.VolumeEnumerationOptions.skipHiddenVolumes`.
    pub const SKIP_HIDDEN_VOLUMES: FileManagerVolumeEnumerationOptions =
        FileManagerVolumeEnumerationOptions(2);

    /// `Foundation.FileManager.VolumeEnumerationOptions.produceFileReferenceURLs`.
    pub const PRODUCE_FILE_REFERENCE_UR_LS: FileManagerVolumeEnumerationOptions =
        FileManagerVolumeEnumerationOptions(4);
}

/// `Foundation.FileProtectionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileProtectionType")
)]
pub struct FileProtectionType {
    pub(crate) absent: Absent,
}

impl Clone for FileProtectionType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
