// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManager {
    /// `Foundation.FileManager.setUbiquitous(_:itemAt:destinationURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setUbiquitous(_:itemAt:destinationURL:)", throws)
    )]
    pub fn set_ubiquitous(
        &self,
        flag: bool,
        url: &Url,
        destination_url: &Url,
    ) -> Result<(), Error> {
        let _ = (flag, url, destination_url);
        match self.absent {}
    }

    /// `Foundation.FileManager.isUbiquitousItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isUbiquitousItem(at:)"))]
    pub fn is_ubiquitous_item(&self, url: &Url) -> bool {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.FileManager.startDownloadingUbiquitousItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "startDownloadingUbiquitousItem(at:)", throws)
    )]
    pub fn start_downloading_ubiquitous_item(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.FileManager.evictUbiquitousItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "evictUbiquitousItem(at:)", throws)
    )]
    pub fn evict_ubiquitous_item(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.FileManager.url(forUbiquityContainerIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(forUbiquityContainerIdentifier:)")
    )]
    pub fn url_for_ubiquity_container_identifier(
        &self,
        container_identifier: Option<&str>,
    ) -> Option<Url> {
        let _ = container_identifier;
        match self.absent {}
    }

    /// `Foundation.FileManager.containerURL(forSecurityApplicationGroupIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "containerURL(forSecurityApplicationGroupIdentifier:)")
    )]
    pub fn container_url(&self, group_identifier: &str) -> Option<Url> {
        let _ = group_identifier;
        match self.absent {}
    }

    /// `Foundation.FileManager.homeDirectoryForCurrentUser`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "homeDirectoryForCurrentUser", available = "macOS 15.0")
    )]
    pub fn home_directory_for_current_user(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.FileManager.temporaryDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "temporaryDirectory"))]
    pub fn temporary_directory(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.FileManager.homeDirectory(forUser:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "homeDirectory(forUser:)", available = "macOS 15.0")
    )]
    pub fn home_directory(&self, user_name: &str) -> Option<Url> {
        let _ = user_name;
        match self.absent {}
    }

    /// `Foundation.FileManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FileManager {
        platform.never()
    }
}

/// `Foundation.FileManager.DirectoryEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.DirectoryEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerDirectoryEnumerationOptions(pub usize);

impl FileManagerDirectoryEnumerationOptions {
    /// `Foundation.FileManager.DirectoryEnumerationOptions.skipsSubdirectoryDescendants`.
    pub const SKIPS_SUBDIRECTORY_DESCENDANTS: FileManagerDirectoryEnumerationOptions =
        FileManagerDirectoryEnumerationOptions(1);

    /// `Foundation.FileManager.DirectoryEnumerationOptions.skipsPackageDescendants`.
    pub const SKIPS_PACKAGE_DESCENDANTS: FileManagerDirectoryEnumerationOptions =
        FileManagerDirectoryEnumerationOptions(2);

    /// `Foundation.FileManager.DirectoryEnumerationOptions.skipsHiddenFiles`.
    pub const SKIPS_HIDDEN_FILES: FileManagerDirectoryEnumerationOptions =
        FileManagerDirectoryEnumerationOptions(4);

    /// `Foundation.FileManager.DirectoryEnumerationOptions.includesDirectoriesPostOrder`.
    pub const INCLUDES_DIRECTORIES_POST_ORDER: FileManagerDirectoryEnumerationOptions =
        FileManagerDirectoryEnumerationOptions(8);

    /// `Foundation.FileManager.DirectoryEnumerationOptions.producesRelativePathURLs`.
    pub const PRODUCES_RELATIVE_PATH_UR_LS: FileManagerDirectoryEnumerationOptions =
        FileManagerDirectoryEnumerationOptions(16);
}

impl std::ops::BitOr for FileManagerDirectoryEnumerationOptions {
    type Output = FileManagerDirectoryEnumerationOptions;

    fn bitor(
        self,
        other: FileManagerDirectoryEnumerationOptions,
    ) -> FileManagerDirectoryEnumerationOptions {
        FileManagerDirectoryEnumerationOptions(self.0 | other.0)
    }
}

/// `Foundation.FileManager.DirectoryEnumerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.FileManager.DirectoryEnumerator")
)]
pub struct FileManagerDirectoryEnumerator {
    absent: Absent,
}

impl Clone for FileManagerDirectoryEnumerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileManagerDirectoryEnumerator {
    /// The value as a `Foundation.NSEnumerator`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.FileManager.DirectoryEnumerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<FileManagerDirectoryEnumerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &FileManagerDirectoryEnumerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
