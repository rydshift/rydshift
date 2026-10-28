// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileManager {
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

    /// `Foundation.FileManager.destinationOfSymbolicLink(atPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "destinationOfSymbolicLink(atPath:)", throws)
    )]
    pub fn destination_of_symbolic_link(&self, path: &str) -> Result<String, Error> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.copyItem(atPath:toPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "copyItem(atPath:toPath:)", throws)
    )]
    pub fn copy_item_at_path_to_path(&self, src_path: &str, dst_path: &str) -> Result<(), Error> {
        let _ = (src_path, dst_path);
        match self.absent {}
    }

    /// `Foundation.FileManager.moveItem(atPath:toPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveItem(atPath:toPath:)", throws)
    )]
    pub fn move_item_at_path_to_path(&self, src_path: &str, dst_path: &str) -> Result<(), Error> {
        let _ = (src_path, dst_path);
        match self.absent {}
    }

    /// `Foundation.FileManager.linkItem(atPath:toPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "linkItem(atPath:toPath:)", throws)
    )]
    pub fn link_item_at_path_to_path(&self, src_path: &str, dst_path: &str) -> Result<(), Error> {
        let _ = (src_path, dst_path);
        match self.absent {}
    }

    /// `Foundation.FileManager.removeItem(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(atPath:)", throws))]
    pub fn remove_item_at_path(&self, path: &str) -> Result<(), Error> {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.copyItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copyItem(at:to:)", throws))]
    pub fn copy_item_at_to(&self, src_url: &Url, dst_url: &Url) -> Result<(), Error> {
        let _ = (src_url, dst_url);
        match self.absent {}
    }

    /// `Foundation.FileManager.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)", throws))]
    pub fn move_item_at_to(&self, src_url: &Url, dst_url: &Url) -> Result<(), Error> {
        let _ = (src_url, dst_url);
        match self.absent {}
    }

    /// `Foundation.FileManager.linkItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "linkItem(at:to:)", throws))]
    pub fn link_item_at_to(&self, src_url: &Url, dst_url: &Url) -> Result<(), Error> {
        let _ = (src_url, dst_url);
        match self.absent {}
    }
}

impl FileManager {
    /// `Foundation.FileManager.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)", throws))]
    pub fn remove_item_at(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.FileManager.currentDirectoryPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDirectoryPath"))]
    pub fn current_directory_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.FileManager.changeCurrentDirectoryPath(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "changeCurrentDirectoryPath(_:)")
    )]
    pub fn change_current_directory_path(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.fileExists(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileExists(atPath:)"))]
    pub fn file_exists(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.isReadableFile(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isReadableFile(atPath:)"))]
    pub fn is_readable_file(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.isWritableFile(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isWritableFile(atPath:)"))]
    pub fn is_writable_file(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.isExecutableFile(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isExecutableFile(atPath:)"))]
    pub fn is_executable_file(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.isDeletableFile(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDeletableFile(atPath:)"))]
    pub fn is_deletable_file(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.FileManager.contentsEqual(atPath:andPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentsEqual(atPath:andPath:)")
    )]
    pub fn contents_equal(&self, path_1: &str, path_2: &str) -> bool {
        let _ = (path_1, path_2);
        match self.absent {}
    }

    /// `Foundation.FileManager.displayName(atPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayName(atPath:)"))]
    pub fn display_name(&self, path: &str) -> String {
        let _ = path;
        match self.absent {}
    }
}
