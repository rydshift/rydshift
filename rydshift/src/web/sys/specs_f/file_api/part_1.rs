// What `FileAPI` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl File {
    /// `new File(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "File"))]
    pub fn new(scope: &Global, file_bits: &[BlobPart], file_name: &str) -> File {
        let _ = (file_bits, file_name);
        match scope.absent {}
    }

    /// `new File(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "File"))]
    pub fn new_with_options(
        scope: &Global,
        file_bits: &[BlobPart],
        file_name: &str,
        options: &FilePropertyBag,
    ) -> File {
        let _ = (file_bits, file_name, options);
        match scope.absent {}
    }

    /// `File.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `File.lastModified`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastModified"))]
    pub fn last_modified(&self) -> i64 {
        match self.absent {}
    }
}

/// `FileList`: [MDN](https://developer.mozilla.org/docs/Web/API/FileList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileList"))]
pub struct FileList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FileList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileList {}

impl Handle for FileList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FileList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FileList {
    /// `FileList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<File> {
        let _ = index;
        match self.absent {}
    }

    /// `FileList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}

/// `FileReader`: [MDN](https://developer.mozilla.org/docs/Web/API/FileReader).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FileReader"))]
pub struct FileReader {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for FileReader {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for FileReader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FileReader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FileReader {}

impl Handle for FileReader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FileReader {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FileReader"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
