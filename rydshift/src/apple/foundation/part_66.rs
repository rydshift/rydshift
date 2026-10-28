// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManagerDirectoryEnumerator {
    /// `Foundation.FileManager.DirectoryEnumerator.isEnumeratingDirectoryPostOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEnumeratingDirectoryPostOrder")
    )]
    pub fn is_enumerating_directory_post_order(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.FileManager.DirectoryEnumerator.skipDescendents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "skipDescendents()"))]
    pub fn skip_descendents(&self) {
        match self.absent {}
    }

    /// `Foundation.FileManager.DirectoryEnumerator.level`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "level"))]
    pub fn level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.FileManager.DirectoryEnumerator.skipDescendants()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "skipDescendants()"))]
    pub fn skip_descendants(&self) {
        match self.absent {}
    }

    /// `Foundation.FileManager.DirectoryEnumerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FileManagerDirectoryEnumerator {
        platform.never()
    }
}

/// `Foundation.FileManager.ItemReplacementOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.ItemReplacementOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerItemReplacementOptions(pub usize);

impl FileManagerItemReplacementOptions {
    /// `Foundation.FileManager.ItemReplacementOptions.usingNewMetadataOnly`.
    pub const USING_NEW_METADATA_ONLY: FileManagerItemReplacementOptions =
        FileManagerItemReplacementOptions(1);

    /// `Foundation.FileManager.ItemReplacementOptions.withoutDeletingBackupItem`.
    pub const WITHOUT_DELETING_BACKUP_ITEM: FileManagerItemReplacementOptions =
        FileManagerItemReplacementOptions(2);
}

impl std::ops::BitOr for FileManagerItemReplacementOptions {
    type Output = FileManagerItemReplacementOptions;

    fn bitor(self, other: FileManagerItemReplacementOptions) -> FileManagerItemReplacementOptions {
        FileManagerItemReplacementOptions(self.0 | other.0)
    }
}

/// `Foundation.FileManager.SearchPathDirectory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.SearchPathDirectory")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerSearchPathDirectory(pub usize);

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

impl std::ops::BitOr for FileManagerSearchPathDomainMask {
    type Output = FileManagerSearchPathDomainMask;

    fn bitor(self, other: FileManagerSearchPathDomainMask) -> FileManagerSearchPathDomainMask {
        FileManagerSearchPathDomainMask(self.0 | other.0)
    }
}
