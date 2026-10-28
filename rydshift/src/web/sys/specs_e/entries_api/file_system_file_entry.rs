// What `entries-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FileSystemFileEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/FileSystemFileEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileSystemFileEntry"))]
pub struct FileSystemFileEntry {
    pub(in crate::web::sys) parent: FileSystemEntry,
}

impl std::ops::Deref for FileSystemFileEntry {
    type Target = FileSystemEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &FileSystemEntry {
        &self.parent
    }
}

impl Clone for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystemFileEntry {}

impl Handle for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystemFileEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FileSystemFileEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystemFileEntry {
    /// `FileSystemFileEntry.file`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "file"))]
    pub fn file(&self, success_callback: &JsFunction) {
        let _ = success_callback;
        match self.absent {}
    }

    /// `FileSystemFileEntry.file`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "file"))]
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
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileSystem"))]
pub struct FileSystem {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FileSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileSystem {}

impl Handle for FileSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FileSystem"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileSystem {
    /// `FileSystem.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `FileSystem.root`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "root"))]
    pub fn root(&self) -> FileSystemDirectoryEntry {
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.webkitdirectory`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitdirectory`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "webkitdirectory"))]
    pub fn webkitdirectory(
        &self,
        feature: crate::web::sys::features::HtmlInputElementWebkitdirectory,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.webkitdirectory`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitdirectory`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "webkitdirectory"))]
    pub fn set_webkitdirectory(
        &self,
        feature: crate::web::sys::features::HtmlInputElementWebkitdirectory,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLInputElement.webkitEntries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitEntries`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "webkitEntries"))]
    pub fn webkit_entries(
        &self,
        feature: crate::web::sys::features::HtmlInputElementWebkitEntries,
    ) -> Vec<FileSystemEntry> {
        let _ = feature;
        match self.absent {}
    }
}

impl DataTransferItem {
    /// `DataTransferItem.webkitGetAsEntry`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DataTransferItem.webkitGetAsEntry`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "webkitGetAsEntry"))]
    pub fn webkit_get_as_entry(
        &self,
        feature: crate::web::sys::features::DataTransferItemWebkitGetAsEntry,
    ) -> Option<FileSystemEntry> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `FileSystemFlags`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemFlags {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "create"))]
    pub create: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exclusive"))]
    pub exclusive: Option<bool>,
}
