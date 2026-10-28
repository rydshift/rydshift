// What `storage-buckets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl StorageBucket {
    /// `StorageBucket.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.name`).
    #[cfg_attr(rydshift, rydshift::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `StorageBucket.persist`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.persist`).
    #[cfg_attr(rydshift, rydshift::web(method = "persist", throws, promise))]
    pub fn persist(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.persisted`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.persisted`).
    #[cfg_attr(rydshift, rydshift::web(method = "persisted", throws, promise))]
    pub fn persisted(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.estimate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.estimate`).
    #[cfg_attr(rydshift, rydshift::web(method = "estimate", throws, promise))]
    pub fn estimate(&self) -> Promised<Result<StorageEstimate, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.setExpires`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.setExpires`).
    #[cfg_attr(rydshift, rydshift::web(method = "setExpires", throws, promise))]
    pub fn set_expires(&self, expires: f64) -> Promised<Result<(), JsError>> {
        let _ = expires;
        match self.absent {}
    }

    /// `StorageBucket.expires`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.expires`).
    #[cfg_attr(rydshift, rydshift::web(method = "expires", throws, promise))]
    pub fn expires(&self) -> Promised<Result<Option<f64>, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.indexedDB`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.indexedDB`).
    #[cfg_attr(rydshift, rydshift::web(getter = "indexedDB"))]
    pub fn indexed_db(&self) -> IdbFactory {
        match self.absent {}
    }

    /// `StorageBucket.caches`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.caches`).
    #[cfg_attr(rydshift, rydshift::web(getter = "caches"))]
    pub fn caches(&self) -> CacheStorage {
        match self.absent {}
    }

    /// `StorageBucket.getDirectory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.getDirectory`).
    #[cfg_attr(rydshift, rydshift::web(method = "getDirectory", throws, promise))]
    pub fn get_directory(&self) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        match self.absent {}
    }
}

/// The dictionary `StorageBucketOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct StorageBucketOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "persisted"))]
    pub persisted: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "quota"))]
    pub quota: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "expires"))]
    pub expires: Option<f64>,
}
