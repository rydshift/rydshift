// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Url {
    /// `Foundation.URL.standardize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "standardize()"))]
    pub fn standardize(&mut self) {
        match self.absent {}
    }

    /// `Foundation.URL.standardizedFileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardizedFileURL"))]
    pub fn standardized_file_url(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.URL.resolvingSymlinksInPath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvingSymlinksInPath()"))]
    pub fn resolving_symlinks_in_path(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.URL.resolveSymlinksInPath()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolveSymlinksInPath()"))]
    pub fn resolve_symlinks_in_path(&mut self) {
        match self.absent {}
    }

    /// `Foundation.URL.checkResourceIsReachable()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "checkResourceIsReachable()", throws)
    )]
    pub fn check_resource_is_reachable(&self) -> Result<bool, Error> {
        match self.absent {}
    }

    /// `Foundation.URL.checkPromisedItemIsReachable()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "checkPromisedItemIsReachable()", throws)
    )]
    pub fn check_promised_item_is_reachable(&self) -> Result<bool, Error> {
        match self.absent {}
    }

    /// `Foundation.URL.removeAllCachedResourceValues()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAllCachedResourceValues()")
    )]
    pub fn remove_all_cached_resource_values(&mut self) {
        match self.absent {}
    }

    /// `Foundation.URL.writeBookmarkData(_:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "writeBookmarkData(_:to:)", throws)
    )]
    pub fn write_bookmark_data(platform: Platform, data: &[u8], url: &Url) -> Result<(), Error> {
        let _ = (data, url);
        platform.never()
    }

    /// `Foundation.URL.bookmarkData(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bookmarkData(withContentsOf:)", throws)
    )]
    pub fn bookmark_data(platform: Platform, url: &Url) -> Result<Vec<u8>, Error> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.URL.startAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "startAccessingSecurityScopedResource()")
    )]
    pub fn start_accessing_security_scoped_resource(&self) -> bool {
        match self.absent {}
    }
}

impl Url {
    /// `Foundation.URL.stopAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stopAccessingSecurityScopedResource()")
    )]
    pub fn stop_accessing_security_scoped_resource(&self) {
        match self.absent {}
    }

    /// `Foundation.URL.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URL.currentDirectory()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "currentDirectory()"))]
    pub fn current_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.homeDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "homeDirectory"))]
    pub fn home_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.homeDirectory(forUser:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "homeDirectory(forUser:)")
    )]
    pub fn home_directory_for_user(platform: Platform, user: &str) -> Option<Url> {
        let _ = user;
        platform.never()
    }

    /// `Foundation.URL.temporaryDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "temporaryDirectory"))]
    pub fn temporary_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.cachesDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cachesDirectory"))]
    pub fn caches_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.applicationDirectory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationDirectory")
    )]
    pub fn application_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.libraryDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "libraryDirectory"))]
    pub fn library_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.userDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userDirectory"))]
    pub fn user_directory(platform: Platform) -> Url {
        platform.never()
    }
}

impl Url {
    /// `Foundation.URL.documentsDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "documentsDirectory"))]
    pub fn documents_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.desktopDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "desktopDirectory"))]
    pub fn desktop_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.applicationSupportDirectory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationSupportDirectory")
    )]
    pub fn application_support_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.downloadsDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downloadsDirectory"))]
    pub fn downloads_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.moviesDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "moviesDirectory"))]
    pub fn movies_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.musicDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "musicDirectory"))]
    pub fn music_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.picturesDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picturesDirectory"))]
    pub fn pictures_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.sharedPublicDirectory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedPublicDirectory")
    )]
    pub fn shared_public_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.trashDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trashDirectory"))]
    pub fn trash_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}
