// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.FileHandle.AsyncBytes.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.FileHandle.AsyncBytes.Iterator")
)]
pub struct FileHandleAsyncBytesIterator {
    pub(crate) absent: Absent,
}

impl Clone for FileHandleAsyncBytesIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.FileManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.FileManager"))]
pub struct FileManager {
    pub(crate) absent: Absent,
}

impl Clone for FileManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.FileManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<FileManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &FileManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl FileManager {
    /// `Foundation.FileManager.replaceItemAt(_:withItemAt:backupItemName:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "replaceItemAt(_:withItemAt:backupItemName:options:)",
            throws
        )
    )]
    pub fn replace_item_at(
        &self,
        original_item_url: &Url,
        new_item_url: &Url,
        backup_item_name: Option<&str>,
        options: FileManagerItemReplacementOptions,
    ) -> Result<Option<Url>, Error> {
        let _ = (original_item_url, new_item_url, backup_item_name, options);
        match self.absent {}
    }

    /// `Foundation.FileManager.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> FileManager {
        platform.never()
    }

    /// `Foundation.FileManager.mountedVolumeURLs(includingResourceValuesForKeys:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "mountedVolumeURLs(includingResourceValuesForKeys:options:)"
        )
    )]
    pub fn mounted_volume_ur_ls(
        &self,
        property_keys: Option<&[&UrlResourceKey]>,
        options: FileManagerVolumeEnumerationOptions,
    ) -> Option<Vec<Url>> {
        let _ = (property_keys, options);
        match self.absent {}
    }

    /// `Foundation.FileManager.contentsOfDirectory(at:includingPropertiesForKeys:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contentsOfDirectory(at:includingPropertiesForKeys:options:)",
            throws
        )
    )]
    pub fn contents_of_directory_at_including_properties_for_keys_options(
        &self,
        url: &Url,
        keys: Option<&[&UrlResourceKey]>,
        mask: FileManagerDirectoryEnumerationOptions,
    ) -> Result<Vec<Url>, Error> {
        let _ = (url, keys, mask);
        match self.absent {}
    }

    /// `Foundation.FileManager.urls(for:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "urls(for:in:)"))]
    pub fn urls(
        &self,
        directory: FileManagerSearchPathDirectory,
        domain_mask: FileManagerSearchPathDomainMask,
    ) -> Vec<Url> {
        let _ = (directory, domain_mask);
        match self.absent {}
    }

    /// `Foundation.FileManager.url(for:in:appropriateFor:create:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "url(for:in:appropriateFor:create:)", throws)
    )]
    pub fn url_for_in_appropriate_for_create(
        &self,
        directory: FileManagerSearchPathDirectory,
        domain: FileManagerSearchPathDomainMask,
        url: Option<&Url>,
        should_create: bool,
    ) -> Result<Url, Error> {
        let _ = (directory, domain, url, should_create);
        match self.absent {}
    }

    /// `Foundation.FileManager.createSymbolicLink(at:withDestinationURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "createSymbolicLink(at:withDestinationURL:)", throws)
    )]
    pub fn create_symbolic_link_at_with_destination_url(
        &self,
        url: &Url,
        dest_url: &Url,
    ) -> Result<(), Error> {
        let _ = (url, dest_url);
        match self.absent {}
    }

    /// `Foundation.FileManager.contentsOfDirectory(atPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentsOfDirectory(atPath:)", throws)
    )]
    pub fn contents_of_directory_at_path(&self, path: &str) -> Result<Vec<String>, Error> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.subpathsOfDirectory(atPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "subpathsOfDirectory(atPath:)", throws)
    )]
    pub fn subpaths_of_directory(&self, path: &str) -> Result<Vec<String>, Error> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.createSymbolicLink(atPath:withDestinationPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "createSymbolicLink(atPath:withDestinationPath:)", throws)
    )]
    pub fn create_symbolic_link_at_path_with_destination_path(
        &self,
        path: &str,
        dest_path: &str,
    ) -> Result<(), Error> {
        let _ = (path, dest_path);
        match self.absent {}
    }
}
