// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Url {
    /// `Foundation.URL.hasDirectoryPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDirectoryPath"))]
    pub fn has_directory_path(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URL.pathComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.URL.lastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.pathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathExtension"))]
    pub fn path_extension(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.deletingLastPathComponent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deletingLastPathComponent()"))]
    pub fn deleting_last_path_component(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.URL.appendingPathExtension(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathExtension(_:)"))]
    pub fn appending_path_extension(&self, path_extension: &str) -> Url {
        let _ = path_extension;
        match self.absent {}
    }

    /// `Foundation.URL.deletingPathExtension()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deletingPathExtension()"))]
    pub fn deleting_path_extension(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.URL.appendPathExtension(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendPathExtension(_:)"))]
    pub fn append_path_extension(&mut self, path_extension: &str) {
        let _ = path_extension;
        match self.absent {}
    }

    /// `Foundation.URL.deleteLastPathComponent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteLastPathComponent()"))]
    pub fn delete_last_path_component(&mut self) {
        match self.absent {}
    }

    /// `Foundation.URL.deletePathExtension()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deletePathExtension()"))]
    pub fn delete_path_extension(&mut self) {
        match self.absent {}
    }
}

impl Url {
    /// `Foundation.URL.standardized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardized"))]
    pub fn standardized(&self) -> Url {
        match self.absent {}
    }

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

    /// `Foundation.URL.setResourceValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setResourceValues(_:)", throws)
    )]
    pub fn set_resource_values(&mut self, values: &UrlResourceValues) -> Result<(), Error> {
        let _ = values;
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
}
