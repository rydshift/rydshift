// What `file-system-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FileSystemHandle {
    /// `FileSystemHandle.queryPermission`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.queryPermission`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryPermission", promise))]
    pub fn query_permission(
        &self,
        feature: crate::features::FileSystemHandleQueryPermission,
    ) -> Promised<PermissionState> {
        let _ = feature;
        match self.absent {}
    }

    /// `FileSystemHandle.queryPermission`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.queryPermission`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryPermission", promise))]
    pub fn query_permission_with_descriptor(
        &self,
        feature: crate::features::FileSystemHandleQueryPermission,
        descriptor: &FileSystemHandlePermissionDescriptor,
    ) -> Promised<PermissionState> {
        let _ = (feature, descriptor);
        match self.absent {}
    }

    /// `FileSystemHandle.requestPermission`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.requestPermission`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestPermission", throws, promise)
    )]
    pub fn request_permission(
        &self,
        feature: crate::features::FileSystemHandleRequestPermission,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `FileSystemHandle.requestPermission`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.requestPermission`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestPermission", throws, promise)
    )]
    pub fn request_permission_with_descriptor(
        &self,
        feature: crate::features::FileSystemHandleRequestPermission,
        descriptor: &FileSystemHandlePermissionDescriptor,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = (feature, descriptor);
        match self.absent {}
    }
}

impl DataTransferItem {
    /// `DataTransferItem.getAsFileSystemHandle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DataTransferItem.getAsFileSystemHandle`).
    #[cfg_attr(rydshift, rydshift::host(method = "getAsFileSystemHandle", promise))]
    pub fn get_as_file_system_handle(
        &self,
        feature: crate::features::DataTransferItemGetAsFileSystemHandle,
    ) -> Promised<Option<FileSystemHandle>> {
        let _ = feature;
        match self.absent {}
    }
}

impl Window {
    /// `Window.showOpenFilePicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showOpenFilePicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showOpenFilePicker", throws, promise)
    )]
    pub fn show_open_file_picker(
        &self,
        feature: crate::features::WindowShowOpenFilePicker,
    ) -> Promised<Result<Vec<FileSystemFileHandle>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.showOpenFilePicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showOpenFilePicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showOpenFilePicker", throws, promise)
    )]
    pub fn show_open_file_picker_with_options(
        &self,
        feature: crate::features::WindowShowOpenFilePicker,
        options: &OpenFilePickerOptions,
    ) -> Promised<Result<Vec<FileSystemFileHandle>, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Window.showSaveFilePicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showSaveFilePicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showSaveFilePicker", throws, promise)
    )]
    pub fn show_save_file_picker(
        &self,
        feature: crate::features::WindowShowSaveFilePicker,
    ) -> Promised<Result<FileSystemFileHandle, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.showSaveFilePicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showSaveFilePicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showSaveFilePicker", throws, promise)
    )]
    pub fn show_save_file_picker_with_options(
        &self,
        feature: crate::features::WindowShowSaveFilePicker,
        options: &SaveFilePickerOptions,
    ) -> Promised<Result<FileSystemFileHandle, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `Window.showDirectoryPicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showDirectoryPicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showDirectoryPicker", throws, promise)
    )]
    pub fn show_directory_picker(
        &self,
        feature: crate::features::WindowShowDirectoryPicker,
    ) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.showDirectoryPicker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showDirectoryPicker`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "showDirectoryPicker", throws, promise)
    )]
    pub fn show_directory_picker_with_options(
        &self,
        feature: crate::features::WindowShowDirectoryPicker,
        options: &DirectoryPickerOptions,
    ) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// The dictionary `FileSystemHandlePermissionDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct FileSystemHandlePermissionDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "mode"))]
    pub mode: Option<FileSystemPermissionMode>,
}

/// The dictionary `OpenFilePickerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct OpenFilePickerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "types"))]
    pub types: Option<Vec<FilePickerAcceptType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "excludeAcceptAllOption"))]
    pub exclude_accept_all_option: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "startIn"))]
    pub start_in: Option<StartInDirectory>,
    #[cfg_attr(rydshift, rydshift::host(member = "multiple"))]
    pub multiple: Option<bool>,
}

/// The dictionary `SaveFilePickerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SaveFilePickerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "types"))]
    pub types: Option<Vec<FilePickerAcceptType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "excludeAcceptAllOption"))]
    pub exclude_accept_all_option: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "startIn"))]
    pub start_in: Option<StartInDirectory>,
    #[cfg_attr(rydshift, rydshift::host(member = "suggestedName"))]
    pub suggested_name: Option<Option<String>>,
}

/// The dictionary `DirectoryPickerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DirectoryPickerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "startIn"))]
    pub start_in: Option<StartInDirectory>,
    #[cfg_attr(rydshift, rydshift::host(member = "mode"))]
    pub mode: Option<FileSystemPermissionMode>,
}
