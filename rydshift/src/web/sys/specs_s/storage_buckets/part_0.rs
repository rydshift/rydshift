// What `storage-buckets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.storageBuckets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.storageBuckets`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "storageBuckets"))]
    pub fn storage_buckets(
        &self,
        feature: crate::web::sys::features::NavigatorStorageBuckets,
    ) -> StorageBucketManager {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.storageBuckets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.storageBuckets`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "storageBuckets"))]
    pub fn storage_buckets(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorStorageBuckets,
    ) -> StorageBucketManager {
        let _ = feature;
        match self.absent {}
    }
}

/// `StorageBucketManager`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageBucketManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StorageBucketManager"))]
pub struct StorageBucketManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageBucketManager {}

impl Handle for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageBucketManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StorageBucketManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StorageBucketManager {
    /// `StorageBucketManager.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self, name: &str) -> Promised<Result<StorageBucket, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `StorageBucketManager.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys", throws, promise))]
    pub fn keys(&self) -> Promised<Result<Vec<String>, JsError>> {
        match self.absent {}
    }

    /// `StorageBucketManager.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete(&self, name: &str) -> Promised<Result<(), JsError>> {
        let _ = name;
        match self.absent {}
    }
}

/// `StorageBucket`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageBucket).
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StorageBucket"))]
pub struct StorageBucket {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StorageBucket {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageBucket {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageBucket {}

impl Handle for StorageBucket {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageBucket {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StorageBucket"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
