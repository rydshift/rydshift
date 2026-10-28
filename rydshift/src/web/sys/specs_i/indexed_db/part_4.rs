// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl IdbObjectStore {
    /// `IDBObjectStore.getAllRecords`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBObjectStore.getAllRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllRecords", throws))]
    pub fn get_all_records(
        &self,
        feature: crate::web::sys::features::IdbObjectStoreGetAllRecords,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllRecordsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `IDBObjectStore.getAllRecords`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBObjectStore.getAllRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllRecords", throws))]
    pub fn get_all_records_with_options(
        &self,
        feature: crate::web::sys::features::IdbObjectStoreGetAllRecords,
        options: &IdbGetAllOptions,
    ) -> Result<IdbRequest, IdbObjectStoreGetAllRecordsError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `IDBObjectStore.count`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "count", throws))]
    pub fn count(&self) -> Result<IdbRequest, IdbObjectStoreCountError> {
        match self.absent {}
    }

    /// `IDBObjectStore.count`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "count", throws))]
    pub fn count_with_query(
        &self,
        query: &JsValue,
    ) -> Result<IdbRequest, IdbObjectStoreCountError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor(&self) -> Result<IdbRequest, IdbObjectStoreOpenCursorError> {
        match self.absent {}
    }

    /// `IDBObjectStore.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor_with_query(
        &self,
        query: &JsValue,
    ) -> Result<IdbRequest, IdbObjectStoreOpenCursorError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor_with_query_and_direction(
        &self,
        query: &JsValue,
        direction: IdbCursorDirection,
    ) -> Result<IdbRequest, IdbObjectStoreOpenCursorError> {
        let _ = (query, direction);
        match self.absent {}
    }

    /// `IDBObjectStore.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor(&self) -> Result<IdbRequest, IdbObjectStoreOpenKeyCursorError> {
        match self.absent {}
    }

    /// `IDBObjectStore.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor_with_query(
        &self,
        query: &JsValue,
    ) -> Result<IdbRequest, IdbObjectStoreOpenKeyCursorError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBObjectStore.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor_with_query_and_direction(
        &self,
        query: &JsValue,
        direction: IdbCursorDirection,
    ) -> Result<IdbRequest, IdbObjectStoreOpenKeyCursorError> {
        let _ = (query, direction);
        match self.absent {}
    }
}

impl IdbObjectStore {
    /// `IDBObjectStore.index`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "index", throws))]
    pub fn index(&self, name: &str) -> Result<IdbIndex, IdbObjectStoreIndexError> {
        let _ = name;
        match self.absent {}
    }

    /// `IDBObjectStore.createIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createIndex", throws))]
    pub fn create_index(
        &self,
        name: &str,
        key_path: StringOrStringSequence,
    ) -> Result<IdbIndex, IdbObjectStoreCreateIndexError> {
        let _ = (name, key_path);
        match self.absent {}
    }

    /// `IDBObjectStore.createIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createIndex", throws))]
    pub fn create_index_with_options(
        &self,
        name: &str,
        key_path: StringOrStringSequence,
        options: &IdbIndexParameters,
    ) -> Result<IdbIndex, IdbObjectStoreCreateIndexError> {
        let _ = (name, key_path, options);
        match self.absent {}
    }

    /// `IDBObjectStore.deleteIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteIndex", throws))]
    pub fn delete_index(&self, name: &str) -> Result<(), IdbObjectStoreDeleteIndexError> {
        let _ = name;
        match self.absent {}
    }
}

/// `IDBIndex`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBIndex).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBIndex"))]
pub struct IdbIndex {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbIndex {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbIndex {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbIndex {}

impl Handle for IdbIndex {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbIndex {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBIndex"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
