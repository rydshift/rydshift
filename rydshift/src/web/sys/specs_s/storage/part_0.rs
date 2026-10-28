// What `storage` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.storage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "storage"))]
    pub fn storage(&self) -> StorageManager {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.storage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "storage"))]
    pub fn storage(&self) -> StorageManager {
        match self.absent {}
    }
}

/// `StorageManager`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageManager).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StorageManager"))]
pub struct StorageManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StorageManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageManager {}

impl Handle for StorageManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StorageManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StorageManager {
    /// `StorageManager.persisted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "persisted", throws, promise))]
    pub fn persisted(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageManager.persist`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "persist", throws, promise))]
    pub fn persist(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `StorageManager.estimate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "estimate", throws, promise))]
    pub fn estimate(&self) -> Promised<Result<StorageEstimate, JsError>> {
        match self.absent {}
    }
}

/// The dictionary `StorageEstimate`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct StorageEstimate {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usage"))]
    pub usage: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quota"))]
    pub quota: Option<u64>,
}
