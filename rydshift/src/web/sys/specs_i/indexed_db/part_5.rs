// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl IdbIndex {
    /// `IDBIndex.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `IDBIndex.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name", throws))]
    pub fn set_name(&self, value: &str) -> Result<(), IdbIndexSetNameError> {
        let _ = value;
        match self.absent {}
    }

    /// `IDBIndex.objectStore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "objectStore"))]
    pub fn object_store(&self) -> IdbObjectStore {
        match self.absent {}
    }

    /// `IDBIndex.keyPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyPath", throws))]
    pub fn key_path(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBIndex.multiEntry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "multiEntry"))]
    pub fn multi_entry(&self) -> bool {
        match self.absent {}
    }

    /// `IDBIndex.unique`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unique"))]
    pub fn unique(&self) -> bool {
        match self.absent {}
    }

    /// `IDBIndex.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws))]
    pub fn get(&self, query: &JsValue) -> Result<IdbRequest, IdbIndexGetError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBIndex.getKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getKey", throws))]
    pub fn get_key(&self, query: &JsValue) -> Result<IdbRequest, IdbIndexGetKeyError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBIndex.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all(&self) -> Result<IdbRequest, IdbIndexGetAllError> {
        match self.absent {}
    }

    /// `IDBIndex.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all_with_query_or_options(
        &self,
        query_or_options: &JsValue,
    ) -> Result<IdbRequest, IdbIndexGetAllError> {
        let _ = query_or_options;
        match self.absent {}
    }
}

impl IdbIndex {
    /// `IDBIndex.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all_with_query_or_options_and_count(
        &self,
        query_or_options: &JsValue,
        count: u32,
    ) -> Result<IdbRequest, IdbIndexGetAllError> {
        let _ = (query_or_options, count);
        match self.absent {}
    }

    /// `IDBIndex.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys(&self) -> Result<IdbRequest, IdbIndexGetAllKeysError> {
        match self.absent {}
    }

    /// `IDBIndex.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys_with_query_or_options(
        &self,
        query_or_options: &JsValue,
    ) -> Result<IdbRequest, IdbIndexGetAllKeysError> {
        let _ = query_or_options;
        match self.absent {}
    }

    /// `IDBIndex.getAllKeys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllKeys", throws))]
    pub fn get_all_keys_with_query_or_options_and_count(
        &self,
        query_or_options: &JsValue,
        count: u32,
    ) -> Result<IdbRequest, IdbIndexGetAllKeysError> {
        let _ = (query_or_options, count);
        match self.absent {}
    }

    /// `IDBIndex.getAllRecords`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBIndex.getAllRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllRecords", throws))]
    pub fn get_all_records(
        &self,
        feature: crate::web::sys::features::IdbIndexGetAllRecords,
    ) -> Result<IdbRequest, IdbIndexGetAllRecordsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `IDBIndex.getAllRecords`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBIndex.getAllRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllRecords", throws))]
    pub fn get_all_records_with_options(
        &self,
        feature: crate::web::sys::features::IdbIndexGetAllRecords,
        options: &IdbGetAllOptions,
    ) -> Result<IdbRequest, IdbIndexGetAllRecordsError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `IDBIndex.count`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "count", throws))]
    pub fn count(&self) -> Result<IdbRequest, IdbIndexCountError> {
        match self.absent {}
    }

    /// `IDBIndex.count`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "count", throws))]
    pub fn count_with_query(&self, query: &JsValue) -> Result<IdbRequest, IdbIndexCountError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBIndex.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor(&self) -> Result<IdbRequest, IdbIndexOpenCursorError> {
        match self.absent {}
    }

    /// `IDBIndex.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor_with_query(
        &self,
        query: &JsValue,
    ) -> Result<IdbRequest, IdbIndexOpenCursorError> {
        let _ = query;
        match self.absent {}
    }
}
