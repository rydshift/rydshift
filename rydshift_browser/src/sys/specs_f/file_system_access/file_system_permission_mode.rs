// What `file-system-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `FileSystemPermissionMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FileSystemPermissionMode {
    #[cfg_attr(rydshift, rydshift::host(value = "read"))]
    Read,
    #[cfg_attr(rydshift, rydshift::host(value = "readwrite"))]
    Readwrite,
}

/// The dictionary `FilePickerAcceptType`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FilePickerAcceptType {
    #[cfg_attr(rydshift, rydshift::host(member = "description"))]
    pub description: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "accept"))]
    pub accept: Option<Vec<(String, StringOrStringSequence)>>,
}

/// The enumeration `WellKnownDirectory`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WellKnownDirectory {
    #[cfg_attr(rydshift, rydshift::host(value = "desktop"))]
    Desktop,
    #[cfg_attr(rydshift, rydshift::host(value = "documents"))]
    Documents,
    #[cfg_attr(rydshift, rydshift::host(value = "downloads"))]
    Downloads,
    #[cfg_attr(rydshift, rydshift::host(value = "music"))]
    Music,
    #[cfg_attr(rydshift, rydshift::host(value = "pictures"))]
    Pictures,
    #[cfg_attr(rydshift, rydshift::host(value = "videos"))]
    Videos,
}
