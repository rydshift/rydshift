// What `entries-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FileSystemFileEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemFileEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystemFileEntry"))]
pub struct FileSystemFileEntry {
    pub(in crate::sys) parent: FileSystemEntry,
}

impl std::ops::Deref for FileSystemFileEntry {
    type Target = FileSystemEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &FileSystemEntry {
        &self.parent
    }
}

impl Clone for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemFileEntry {}

impl Handle for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemFileEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemFileEntry {
    /// `FileSystemFileEntry.file`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "file"))]
    pub fn file(&self, success_callback: &JsFunction) {
        let _ = success_callback;
        match self.absent {}
    }

    /// `FileSystemFileEntry.file`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "file"))]
    pub fn file_with_error_callback(
        &self,
        success_callback: &JsFunction,
        error_callback: &JsFunction,
    ) {
        let _ = (success_callback, error_callback);
        match self.absent {}
    }
}

/// `FileSystem`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystem).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "FileSystem"))]
pub struct FileSystem {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FileSystem {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystem {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystem {}

impl Handle for FileSystem {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystem {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystem"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystem {
    /// `FileSystem.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `FileSystem.root`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "root"))]
    pub fn root(&self) -> FileSystemDirectoryEntry {
        match self.absent {}
    }
}

impl File {
    /// `File.webkitRelativePath`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.File.webkitRelativePath`).
    #[cfg_attr(rydshift, rydshift::host(getter = "webkitRelativePath"))]
    pub fn webkit_relative_path(&self, feature: crate::features::FileWebkitRelativePath) -> String {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.webkitdirectory`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitdirectory`).
    #[cfg_attr(rydshift, rydshift::host(getter = "webkitdirectory"))]
    pub fn webkitdirectory(
        &self,
        feature: crate::features::HtmlInputElementWebkitdirectory,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.webkitdirectory`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitdirectory`).
    #[cfg_attr(rydshift, rydshift::host(setter = "webkitdirectory"))]
    pub fn set_webkitdirectory(
        &self,
        feature: crate::features::HtmlInputElementWebkitdirectory,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLInputElement.webkitEntries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitEntries`).
    #[cfg_attr(rydshift, rydshift::host(getter = "webkitEntries"))]
    pub fn webkit_entries(
        &self,
        feature: crate::features::HtmlInputElementWebkitEntries,
    ) -> Vec<FileSystemEntry> {
        let _ = feature;
        match self.absent {}
    }
}

impl DataTransferItem {
    /// `DataTransferItem.webkitGetAsEntry`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DataTransferItem.webkitGetAsEntry`).
    #[cfg_attr(rydshift, rydshift::host(method = "webkitGetAsEntry"))]
    pub fn webkit_get_as_entry(
        &self,
        feature: crate::features::DataTransferItemWebkitGetAsEntry,
    ) -> Option<FileSystemEntry> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `FileSystemFlags`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemFlags {
    #[cfg_attr(rydshift, rydshift::host(member = "create"))]
    pub create: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "exclusive"))]
    pub exclusive: Option<bool>,
}
