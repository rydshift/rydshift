// What `saa-non-cookie-storage` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.hasUnpartitionedCookieAccess`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasUnpartitionedCookieAccess`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "hasUnpartitionedCookieAccess", throws, promise)
    )]
    pub fn has_unpartitioned_cookie_access(
        &self,
        feature: crate::web::sys::features::DocumentHasUnpartitionedCookieAccess,
    ) -> Promised<Result<bool, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `StorageAccessHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageAccessHandle).
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StorageAccessHandle"))]
pub struct StorageAccessHandle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StorageAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageAccessHandle {}

impl Handle for StorageAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageAccessHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StorageAccessHandle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StorageAccessHandle {
    /// `StorageAccessHandle.sessionStorage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.sessionStorage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sessionStorage", throws))]
    pub fn session_storage(&self) -> Result<Storage, StorageAccessHandleSessionStorageError> {
        match self.absent {}
    }

    /// `StorageAccessHandle.localStorage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.localStorage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "localStorage", throws))]
    pub fn local_storage(&self) -> Result<Storage, StorageAccessHandleLocalStorageError> {
        match self.absent {}
    }

    /// `StorageAccessHandle.indexedDB`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.indexedDB`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indexedDB", throws))]
    pub fn indexed_db(&self) -> Result<IdbFactory, InvalidStateError> {
        match self.absent {}
    }

    /// `StorageAccessHandle.locks`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.locks`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "locks", throws))]
    pub fn locks(&self) -> Result<LockManager, InvalidStateError> {
        match self.absent {}
    }

    /// `StorageAccessHandle.caches`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.caches`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "caches", throws))]
    pub fn caches(&self) -> Result<CacheStorage, InvalidStateError> {
        match self.absent {}
    }

    /// `StorageAccessHandle.getDirectory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.getDirectory`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDirectory", throws, promise))]
    pub fn get_directory(&self) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        match self.absent {}
    }

    /// `StorageAccessHandle.estimate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.estimate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "estimate", throws, promise))]
    pub fn estimate(&self) -> Promised<Result<StorageEstimate, JsError>> {
        match self.absent {}
    }

    /// `StorageAccessHandle.createObjectURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.createObjectURL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createObjectURL", throws))]
    pub fn create_object_url(&self, obj: BlobOrMediaSource) -> Result<String, InvalidStateError> {
        let _ = obj;
        match self.absent {}
    }

    /// `StorageAccessHandle.revokeObjectURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.revokeObjectURL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "revokeObjectURL", throws))]
    pub fn revoke_object_url(&self, url: &str) -> Result<(), InvalidStateError> {
        let _ = url;
        match self.absent {}
    }

    /// `StorageAccessHandle.BroadcastChannel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.BroadcastChannel`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "BroadcastChannel", throws))]
    pub fn broadcast_channel(&self, name: &str) -> Result<BroadcastChannel, InvalidStateError> {
        let _ = name;
        match self.absent {}
    }
}

impl StorageAccessHandle {
    /// `StorageAccessHandle.SharedWorker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.SharedWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "SharedWorker", throws))]
    pub fn shared_worker(
        &self,
        feature: crate::web::sys::features::StorageAccessHandleSharedWorker,
        script_url: &str,
    ) -> Result<SharedWorker, JsError> {
        let _ = (feature, script_url);
        match self.absent {}
    }

    /// `StorageAccessHandle.SharedWorker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.SharedWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "SharedWorker", throws))]
    pub fn shared_worker_with_options(
        &self,
        feature: crate::web::sys::features::StorageAccessHandleSharedWorker,
        script_url: &str,
        options: StringOrSharedWorkerOptions,
    ) -> Result<SharedWorker, JsError> {
        let _ = (feature, script_url, options);
        match self.absent {}
    }
}

/// The enumeration `SameSiteCookiesType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SameSiteCookiesType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}
