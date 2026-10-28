// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManager {
    /// `Foundation.FileManager.componentsToDisplay(forPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "componentsToDisplay(forPath:)")
    )]
    pub fn components_to_display(&self, path: &str) -> Option<Vec<String>> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.enumerator(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enumerator(atPath:)"))]
    pub fn enumerator(&self, path: &str) -> Option<FileManagerDirectoryEnumerator> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.subpaths(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subpaths(atPath:)"))]
    pub fn subpaths(&self, path: &str) -> Option<Vec<String>> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.contents(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contents(atPath:)"))]
    pub fn contents(&self, path: &str) -> Option<Vec<u8>> {
        let _ = path;
        match self.absent {}
    }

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
}

impl FileManager {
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

/// `any Foundation.FileManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.FileManagerDelegate")
)]
pub struct AnyFileManagerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyFileManagerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyFileManagerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyFileManagerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyFileManagerDelegate {
    /// An object that conforms to `Foundation.FileManagerDelegate` by `value`'s impl of `FileManagerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: FileManagerDelegate>(main: MainThread, value: T) -> AnyFileManagerDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.FileManagerDelegate`, which a type conforms to through an adapter: `AnyFileManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.FileManagerDelegate")
)]
pub trait FileManagerDelegate: Sized + 'static {}

/// `Foundation.FileManager.DirectoryEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.FileManager.DirectoryEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileManagerDirectoryEnumerationOptions(pub usize);

impl std::ops::BitOr for FileManagerDirectoryEnumerationOptions {
    type Output = FileManagerDirectoryEnumerationOptions;

    fn bitor(
        self,
        other: FileManagerDirectoryEnumerationOptions,
    ) -> FileManagerDirectoryEnumerationOptions {
        FileManagerDirectoryEnumerationOptions(self.0 | other.0)
    }
}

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
