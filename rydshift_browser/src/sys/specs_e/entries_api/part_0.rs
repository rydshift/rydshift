// What `entries-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl File {
    /// `File.webkitRelativePath`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.File.webkitRelativePath`).
    #[cfg_attr(rydshift, rydshift::host(getter = "webkitRelativePath"))]
    pub fn webkit_relative_path(&self, feature: crate::features::FileWebkitRelativePath) -> String {
        let _ = feature;
        match self.absent {}
    }
}

/// `FileSystemEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemEntry"))]
pub struct FileSystemEntry {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FileSystemEntry {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemEntry {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemEntry {}

impl Handle for FileSystemEntry {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemEntry {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemEntry {
    /// `FileSystemEntry.isFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isFile"))]
    pub fn is_file(&self) -> bool {
        match self.absent {}
    }

    /// `FileSystemEntry.isDirectory`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isDirectory"))]
    pub fn is_directory(&self) -> bool {
        match self.absent {}
    }

    /// `FileSystemEntry.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `FileSystemEntry.fullPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "fullPath"))]
    pub fn full_path(&self) -> String {
        match self.absent {}
    }

    /// `FileSystemEntry.filesystem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "filesystem"))]
    pub fn filesystem(&self) -> FileSystem {
        match self.absent {}
    }

    /// `FileSystemEntry.getParent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getParent"))]
    pub fn get_parent(&self) {
        match self.absent {}
    }

    /// `FileSystemEntry.getParent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getParent"))]
    pub fn get_parent_with_success_callback(&self, success_callback: &JsFunction) {
        let _ = success_callback;
        match self.absent {}
    }

    /// `FileSystemEntry.getParent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getParent"))]
    pub fn get_parent_with_success_callback_and_error_callback(
        &self,
        success_callback: &JsFunction,
        error_callback: &JsFunction,
    ) {
        let _ = (success_callback, error_callback);
        match self.absent {}
    }
}

/// `FileSystemDirectoryEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemDirectoryEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemDirectoryEntry"))]
pub struct FileSystemDirectoryEntry {
    pub(in crate::sys) parent: FileSystemEntry,
}

impl std::ops::Deref for FileSystemDirectoryEntry {
    type Target = FileSystemEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &FileSystemEntry {
        &self.parent
    }
}

impl Clone for FileSystemDirectoryEntry {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemDirectoryEntry {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemDirectoryEntry {}

impl Handle for FileSystemDirectoryEntry {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemDirectoryEntry {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemDirectoryEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
