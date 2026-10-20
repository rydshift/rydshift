// What `storage-buckets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `StorageBucketManager`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageBucketManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager`).
#[cfg_attr(rydshift, rydshift::host(interface = "StorageBucketManager"))]
pub struct StorageBucketManager {
    pub(in crate::sys) absent: Absent,
}

impl Clone for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageBucketManager {}

impl Handle for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "StorageBucketManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StorageBucketManager {
    /// `StorageBucketManager.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.open`).
    #[cfg_attr(rydshift, rydshift::host(method = "open", throws, promise))]
    pub fn open(&self, name: &str) -> Promised<Result<StorageBucket, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `StorageBucketManager.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.open`).
    #[cfg_attr(rydshift, rydshift::host(method = "open", throws, promise))]
    pub fn open_with_options(
        &self,
        name: &str,
        options: &StorageBucketOptions,
    ) -> Promised<Result<StorageBucket, JsError>> {
        let _ = (name, options);
        match self.absent {}
    }

    /// `StorageBucketManager.keys`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.keys`).
    #[cfg_attr(rydshift, rydshift::host(method = "keys", throws, promise))]
    pub fn keys(&self) -> Promised<Result<Vec<String>, JsError>> {
        match self.absent {}
    }

    /// `StorageBucketManager.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete", throws, promise))]
    pub fn delete(&self, name: &str) -> Promised<Result<(), JsError>> {
        let _ = name;
        match self.absent {}
    }
}

/// `StorageBucket`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageBucket).
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket`).
#[cfg_attr(rydshift, rydshift::host(interface = "StorageBucket"))]
pub struct StorageBucket {
    pub(in crate::sys) absent: Absent,
}

impl Clone for StorageBucket {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageBucket {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageBucket {}

impl Handle for StorageBucket {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageBucket {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "StorageBucket"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StorageBucket {
    /// `StorageBucket.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `StorageBucket.persist`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.persist`).
    #[cfg_attr(rydshift, rydshift::host(method = "persist", throws, promise))]
    pub fn persist(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.persisted`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.persisted`).
    #[cfg_attr(rydshift, rydshift::host(method = "persisted", throws, promise))]
    pub fn persisted(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.estimate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.estimate`).
    #[cfg_attr(rydshift, rydshift::host(method = "estimate", throws, promise))]
    pub fn estimate(&self) -> Promised<Result<StorageEstimate, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.setExpires`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.setExpires`).
    #[cfg_attr(rydshift, rydshift::host(method = "setExpires", throws, promise))]
    pub fn set_expires(&self, expires: f64) -> Promised<Result<(), JsError>> {
        let _ = expires;
        match self.absent {}
    }

    /// `StorageBucket.expires`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.expires`).
    #[cfg_attr(rydshift, rydshift::host(method = "expires", throws, promise))]
    pub fn expires(&self) -> Promised<Result<Option<f64>, JsError>> {
        match self.absent {}
    }

    /// `StorageBucket.indexedDB`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.indexedDB`).
    #[cfg_attr(rydshift, rydshift::host(getter = "indexedDB"))]
    pub fn indexed_db(&self) -> IdbFactory {
        match self.absent {}
    }

    /// `StorageBucket.caches`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.caches`).
    #[cfg_attr(rydshift, rydshift::host(getter = "caches"))]
    pub fn caches(&self) -> CacheStorage {
        match self.absent {}
    }

    /// `StorageBucket.getDirectory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket.getDirectory`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDirectory", throws, promise))]
    pub fn get_directory(&self) -> Promised<Result<FileSystemDirectoryHandle, JsError>> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.storageBuckets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.storageBuckets`).
    #[cfg_attr(rydshift, rydshift::host(getter = "storageBuckets"))]
    pub fn storage_buckets(
        &self,
        feature: crate::features::NavigatorStorageBuckets,
    ) -> StorageBucketManager {
        let _ = feature;
        match self.absent {}
    }
}
