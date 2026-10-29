// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSURL.setResourceValue(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setResourceValue(_:forKey:)", throws)
    )]
    pub fn set_resource_value(
        &self,
        value: Option<&NsObject>,
        key: &UrlResourceKey,
    ) -> Result<(), Error> {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSURL.removeCachedResourceValue(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeCachedResourceValue(forKey:)")
    )]
    pub fn remove_cached_resource_value(&self, key: &UrlResourceKey) {
        let _ = key;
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

    /// `Foundation.NSURL.bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "bookmarkData(options:includingResourceValuesForKeys:relativeTo:)",
            throws
        )
    )]
    pub fn bookmark_data_options_including_resource_values_for_keys_relative_to(
        &self,
        options: NsurlBookmarkCreationOptions,
        keys: Option<&[&UrlResourceKey]>,
        relative_url: Option<&Url>,
    ) -> Result<Vec<u8>, Error> {
        let _ = (options, keys, relative_url);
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
}

impl Nsurl {
    /// `Foundation.NSURL.bookmarkData(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bookmarkData(withContentsOf:)", throws)
    )]
    pub fn bookmark_data_with_contents_of(
        platform: Platform,
        bookmark_file_url: &Url,
    ) -> Result<Vec<u8>, Error> {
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

    /// `Foundation.NSURL.stopAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stopAccessingSecurityScopedResource()")
    )]
    pub fn stop_accessing_security_scoped_resource(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURL.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Nsurl> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPathComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileURL(withPathComponents:)")
    )]
    pub fn file_url_with_path_components(platform: Platform, components: &[&str]) -> Option<Url> {
        let _ = components;
        platform.never()
    }

    /// `Foundation.NSURL.pathComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Foundation.NSURL.lastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.pathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathExtension"))]
    pub fn path_extension(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.appendingPathComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathComponent(_:)"))]
    pub fn appending_path_component(&self, path_component: &str) -> Option<Url> {
        let _ = path_component;
        match self.absent {}
    }
}
