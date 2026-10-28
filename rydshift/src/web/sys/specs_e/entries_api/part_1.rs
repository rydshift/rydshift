// What `entries-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FileSystemDirectoryEntry {
    /// `FileSystemDirectoryEntry.createReader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createReader"))]
    pub fn create_reader(&self) -> FileSystemDirectoryReader {
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFile"))]
    pub fn get_file(&self) {
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFile"))]
    pub fn get_file_with_path(&self, path: Option<&str>) {
        let _ = path;
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFile"))]
    pub fn get_file_with_path_and_options(&self, path: Option<&str>, options: &FileSystemFlags) {
        let _ = (path, options);
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFile"))]
    pub fn get_file_with_path_and_options_and_success_callback(
        &self,
        path: Option<&str>,
        options: &FileSystemFlags,
        success_callback: &JsFunction,
    ) {
        let _ = (path, options, success_callback);
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getFile"))]
    pub fn get_file_with_path_and_options_and_success_callback_and_error_callback(
        &self,
        path: Option<&str>,
        options: &FileSystemFlags,
        success_callback: &JsFunction,
        error_callback: &JsFunction,
    ) {
        let _ = (path, options, success_callback, error_callback);
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory"))]
    pub fn get_directory(&self) {
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory"))]
    pub fn get_directory_with_path(&self, path: Option<&str>) {
        let _ = path;
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory"))]
    pub fn get_directory_with_path_and_options(
        &self,
        path: Option<&str>,
        options: &FileSystemFlags,
    ) {
        let _ = (path, options);
        match self.absent {}
    }

    /// `FileSystemDirectoryEntry.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory"))]
    pub fn get_directory_with_path_and_options_and_success_callback(
        &self,
        path: Option<&str>,
        options: &FileSystemFlags,
        success_callback: &JsFunction,
    ) {
        let _ = (path, options, success_callback);
        match self.absent {}
    }
}

impl FileSystemDirectoryEntry {
    /// `FileSystemDirectoryEntry.getDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory"))]
    pub fn get_directory_with_path_and_options_and_success_callback_and_error_callback(
        &self,
        path: Option<&str>,
        options: &FileSystemFlags,
        success_callback: &JsFunction,
        error_callback: &JsFunction,
    ) {
        let _ = (path, options, success_callback, error_callback);
        match self.absent {}
    }
}

/// `FileSystemDirectoryReader`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemDirectoryReader).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileSystemDirectoryReader"))]
pub struct FileSystemDirectoryReader {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FileSystemDirectoryReader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemDirectoryReader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemDirectoryReader {}

impl Handle for FileSystemDirectoryReader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemDirectoryReader {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "FileSystemDirectoryReader")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemDirectoryReader {
    /// `FileSystemDirectoryReader.readEntries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readEntries", throws))]
    pub fn read_entries(&self, success_callback: &JsFunction) -> Result<(), JsError> {
        let _ = success_callback;
        match self.absent {}
    }

    /// `FileSystemDirectoryReader.readEntries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readEntries", throws))]
    pub fn read_entries_with_error_callback(
        &self,
        success_callback: &JsFunction,
        error_callback: &JsFunction,
    ) -> Result<(), JsError> {
        let _ = (success_callback, error_callback);
        match self.absent {}
    }
}
