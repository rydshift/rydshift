// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl IdbTransaction {
    /// `IDBTransaction.oncomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncomplete"))]
    pub fn oncomplete(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBTransaction.oncomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncomplete"))]
    pub fn set_oncomplete(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IDBTransaction.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBTransaction.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Window {
    /// `Window.indexedDB`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indexedDB", throws))]
    pub fn indexed_db(&self) -> Result<IdbFactory, JsError> {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.indexedDB`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indexedDB", throws))]
    pub fn indexed_db(&self) -> Result<IdbFactory, JsError> {
        match self.absent {}
    }
}

impl Global {
    /// `Global.indexedDB`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indexedDB", throws))]
    pub fn indexed_db(&self) -> Result<IdbFactory, JsError> {
        match self.absent {}
    }
}

/// The enumeration `IDBRequestReadyState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdbRequestReadyState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pending"))]
    Pending,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "done"))]
    Done,
}

/// The dictionary `IDBVersionChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbVersionChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "oldVersion"))]
    pub old_version: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "newVersion"))]
    pub new_version: Option<Option<u64>>,
}

/// The dictionary `IDBDatabaseInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbDatabaseInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "version"))]
    pub version: Option<u64>,
}

/// The enumeration `IDBTransactionMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdbTransactionMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "readonly"))]
    Readonly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "readwrite"))]
    Readwrite,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "versionchange"))]
    Versionchange,
}

/// The dictionary `IDBTransactionOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbTransactionOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "durability"))]
    pub durability: Option<IdbTransactionDurability>,
}

/// The dictionary `IDBObjectStoreParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbObjectStoreParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "keyPath"))]
    pub key_path: Option<Option<StringOrStringSequence>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "autoIncrement"))]
    pub auto_increment: Option<bool>,
}

/// The dictionary `IDBGetAllOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbGetAllOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "query"))]
    pub query: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "count"))]
    pub count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "direction"))]
    pub direction: Option<IdbCursorDirection>,
}

/// The enumeration `IDBCursorDirection`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdbCursorDirection {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "next"))]
    Next,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nextunique"))]
    Nextunique,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "prev"))]
    Prev,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "prevunique"))]
    Prevunique,
}

/// The dictionary `IDBIndexParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdbIndexParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unique"))]
    pub unique: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "multiEntry"))]
    pub multi_entry: Option<bool>,
}

/// The enumeration `IDBTransactionDurability`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IdbTransactionDurability {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "strict"))]
    Strict,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "relaxed"))]
    Relaxed,
}
