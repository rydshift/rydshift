// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBCursorWithValue`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBCursorWithValue).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "IDBCursorWithValue"))]
pub struct IdbCursorWithValue {
    pub(in crate::sys) parent: IdbCursor,
}

impl std::ops::Deref for IdbCursorWithValue {
    type Target = IdbCursor;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &IdbCursor {
        &self.parent
    }
}

impl Clone for IdbCursorWithValue {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbCursorWithValue {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbCursorWithValue {}

impl Handle for IdbCursorWithValue {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbCursorWithValue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBCursorWithValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbCursorWithValue {
    /// `IDBCursorWithValue.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value", throws))]
    pub fn value(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }
}

/// `IDBTransaction`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBTransaction).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "IDBTransaction"))]
pub struct IdbTransaction {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for IdbTransaction {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for IdbTransaction {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbTransaction {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbTransaction {}

impl Handle for IdbTransaction {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbTransaction {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBTransaction"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbTransaction {
    /// `IDBTransaction.objectStoreNames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "objectStoreNames"))]
    pub fn object_store_names(&self) -> DomStringList {
        match self.absent {}
    }

    /// `IDBTransaction.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mode", throws))]
    pub fn mode(&self) -> Result<IdbTransactionMode, JsError> {
        match self.absent {}
    }

    /// `IDBTransaction.durability`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IDBTransaction.durability`).
    #[cfg_attr(rydshift, rydshift::host(getter = "durability"))]
    pub fn durability(
        &self,
        feature: crate::features::IdbTransactionDurability,
    ) -> IdbTransactionDurability {
        let _ = feature;
        match self.absent {}
    }

    /// `IDBTransaction.db`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "db"))]
    pub fn db(&self) -> IdbDatabase {
        match self.absent {}
    }

    /// `IDBTransaction.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "error"))]
    pub fn error(&self) -> Option<DomException> {
        match self.absent {}
    }

    /// `IDBTransaction.objectStore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "objectStore", throws))]
    pub fn object_store(
        &self,
        name: &str,
    ) -> Result<IdbObjectStore, IdbTransactionObjectStoreError> {
        let _ = name;
        match self.absent {}
    }

    /// `IDBTransaction.commit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "commit", throws))]
    pub fn commit(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `IDBTransaction.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "abort", throws))]
    pub fn abort(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `IDBTransaction.onabort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onabort"))]
    pub fn onabort(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBTransaction.onabort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onabort"))]
    pub fn set_onabort(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
