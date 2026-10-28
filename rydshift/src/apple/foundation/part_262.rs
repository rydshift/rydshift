// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Url {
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

    /// `Foundation.URL.init(filePath:directoryHint:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(filePath:directoryHint:relativeTo:)")
    )]
    pub fn with_file_path_directory_hint_relative_to(
        platform: Platform,
        path: &str,
        directory_hint: UrlDirectoryHint,
        base: Option<&Url>,
    ) -> Url {
        let _ = (path, directory_hint, base);
        platform.never()
    }

    /// `Foundation.URL.appending(queryItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appending(queryItems:)"))]
    pub fn appending(&self, query_items: &[&UrlQueryItem]) -> Url {
        let _ = query_items;
        match self.absent {}
    }

    /// `Foundation.URL.append(queryItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(queryItems:)"))]
    pub fn append(&mut self, query_items: &[&UrlQueryItem]) {
        let _ = query_items;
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
}

impl Url {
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
}

impl Url {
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

    /// `Foundation.URL.init(for:in:appropriateFor:create:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:in:appropriateFor:create:)", throws)
    )]
    pub fn with_for_in_appropriate_for_create(
        platform: Platform,
        directory: FileManagerSearchPathDirectory,
        domain: FileManagerSearchPathDomainMask,
        url: Option<&Url>,
        should_create: bool,
    ) -> Result<Url, Error> {
        let _ = (directory, domain, url, should_create);
        platform.never()
    }

    /// `Foundation.URL.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.init(fileReferenceLiteralResourceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileReferenceLiteralResourceName:)")
    )]
    pub fn with_file_reference_literal_resource_name(platform: Platform, name: &str) -> Url {
        let _ = name;
        platform.never()
    }

    /// `Foundation.URL.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.resourceBytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceBytes"))]
    pub fn resource_bytes(&self) -> UrlAsyncBytes {
        match self.absent {}
    }
}
