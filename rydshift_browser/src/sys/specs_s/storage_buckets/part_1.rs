// What `storage-buckets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WorkerNavigator {
    /// `WorkerNavigator.storageBuckets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.storageBuckets`).
    #[cfg_attr(rydshift, rydshift::host(getter = "storageBuckets"))]
    pub fn storage_buckets(
        &self,
        feature: crate::features::WorkerNavigatorStorageBuckets,
    ) -> StorageBucketManager {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `StorageBucketOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct StorageBucketOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "persisted"))]
    pub persisted: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "quota"))]
    pub quota: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "expires"))]
    pub expires: Option<f64>,
}
