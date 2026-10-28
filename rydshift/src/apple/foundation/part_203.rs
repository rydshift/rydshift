// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Nsurl {
    /// `Foundation.NSURL.resourceSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceSpecifier"))]
    pub fn resource_specifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSURL.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password"))]
    pub fn password(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment"))]
    pub fn fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query"))]
    pub fn query(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.relativePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativePath"))]
    pub fn relative_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.hasDirectoryPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDirectoryPath"))]
    pub fn has_directory_path(&self) -> bool {
        match self.absent {}
    }
}

impl Nsurl {
    /// `Foundation.NSURL.isFileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFileURL"))]
    pub fn is_file_url(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURL.standardized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardized"))]
    pub fn standardized(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.isFileReferenceURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isFileReferenceURL()"))]
    pub fn is_file_reference_url(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURL.fileReferenceURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileReferenceURL()"))]
    pub fn file_reference_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.filePathURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filePathURL"))]
    pub fn file_path_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.removeAllCachedResourceValues()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAllCachedResourceValues()")
    )]
    pub fn remove_all_cached_resource_values(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURL.writeBookmarkData(_:to:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "writeBookmarkData(_:to:options:)", throws)
    )]
    pub fn write_bookmark_data(
        platform: Platform,
        bookmark_data: &[u8],
        bookmark_file_url: &Url,
        options: isize,
    ) -> Result<(), Error> {
        let _ = (bookmark_data, bookmark_file_url, options);
        platform.never()
    }

    /// `Foundation.NSURL.bookmarkData(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bookmarkData(withContentsOf:)", throws)
    )]
    pub fn bookmark_data(platform: Platform, bookmark_file_url: &Url) -> Result<Vec<u8>, Error> {
        let _ = bookmark_file_url;
        platform.never()
    }

    /// `Foundation.NSURL.init(resolvingAliasFileAt:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(resolvingAliasFileAt:options:)", throws)
    )]
    pub fn with_resolving_alias_file_at_options(
        platform: Platform,
        url: &Url,
        options: NsurlBookmarkResolutionOptions,
    ) -> Result<Nsurl, Error> {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.NSURL.startAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "startAccessingSecurityScopedResource()")
    )]
    pub fn start_accessing_security_scoped_resource(&self) -> bool {
        match self.absent {}
    }
}
