// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBObjectStore`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBObjectStore).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBObjectStore"))]
pub struct IdbObjectStore {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbObjectStore {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbObjectStore {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbObjectStore {}

impl Handle for IdbObjectStore {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbObjectStore {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBObjectStore"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbObjectStore {
    /// `IDBObjectStore.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `IDBObjectStore.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name", throws))]
    pub fn set_name(&self, value: &str) -> Result<(), IdbObjectStoreSetNameError> {
        let _ = value;
        match self.absent {}
    }

    /// `IDBObjectStore.keyPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyPath", throws))]
    pub fn key_path(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBObjectStore.indexNames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indexNames"))]
    pub fn index_names(&self) -> DomStringList {
        match self.absent {}
    }

    /// `IDBObjectStore.transaction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transaction"))]
    pub fn transaction(&self) -> IdbTransaction {
        match self.absent {}
    }

    /// `IDBObjectStore.autoIncrement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autoIncrement"))]
    pub fn auto_increment(&self) -> bool {
        match self.absent {}
    }

    /// `IDBObjectStore.put`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "put", throws))]
    pub fn put(&self, value: &JsValue) -> Result<IdbRequest, JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `IDBObjectStore.put`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "put", throws))]
    pub fn put_with_key(&self, value: &JsValue, key: &JsValue) -> Result<IdbRequest, JsError> {
        let _ = (value, key);
        match self.absent {}
    }

    /// `IDBObjectStore.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add(&self, value: &JsValue) -> Result<IdbRequest, JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `IDBObjectStore.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add_with_key(&self, value: &JsValue, key: &JsValue) -> Result<IdbRequest, JsError> {
        let _ = (value, key);
        match self.absent {}
    }
}

impl IdbObjectStore {
    /// `IDBObjectStore.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws))]
    pub fn delete(&self, query: &JsValue) -> Result<IdbRequest, IdbObjectStoreDeleteError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<IdbRequest, IdbObjectStoreClearError> {
        match self.absent {}
    }

    /// `IDBObjectStore.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws))]
    pub fn get(&self, query: &JsValue) -> Result<IdbRequest, IdbObjectStoreGetError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.getKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getKey", throws))]
    pub fn get_key(&self, query: &JsValue) -> Result<IdbRequest, IdbObjectStoreGetKeyError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all(&self) -> Result<IdbRequest, IdbObjectStoreGetAllError> {
        match self.absent {}
    }

    /// `IDBObjectStore.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all_with_query_or_options(
        &self,
        query_or_options: &JsValue,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllError> {
        let _ = query_or_options;
        match self.absent {}
    }

    /// `IDBObjectStore.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all_with_query_or_options_and_count(
        &self,
        query_or_options: &JsValue,
        count: u32,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllError> {
        let _ = (query_or_options, count);
        match self.absent {}
    }

    /// `IDBObjectStore.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys(&self) -> Result<IdbRequest, IdbObjectStoreGetAllKeysError> {
        match self.absent {}
    }

    /// `IDBObjectStore.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys_with_query_or_options(
        &self,
        query_or_options: &JsValue,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllKeysError> {
        let _ = query_or_options;
        match self.absent {}
    }

    /// `IDBObjectStore.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys_with_query_or_options_and_count(
        &self,
        query_or_options: &JsValue,
        count: u32,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllKeysError> {
        let _ = (query_or_options, count);
        match self.absent {}
    }
}
