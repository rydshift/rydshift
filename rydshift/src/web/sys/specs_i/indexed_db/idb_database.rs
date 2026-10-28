// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBDatabase`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBDatabase).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBDatabase"))]
pub struct IdbDatabase {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for IdbDatabase {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for IdbDatabase {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbDatabase {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbDatabase {}

impl Handle for IdbDatabase {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbDatabase {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBDatabase"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbDatabase {
    /// `IDBDatabase.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `IDBDatabase.version`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "version"))]
    pub fn version(&self) -> u64 {
        match self.absent {}
    }

    /// `IDBDatabase.objectStoreNames`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "objectStoreNames"))]
    pub fn object_store_names(&self) -> DomStringList {
        match self.absent {}
    }

    /// `IDBDatabase.transaction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transaction", throws))]
    pub fn transaction(
        &self,
        store_names: StringOrStringSequence,
    ) -> Result<IdbTransaction, IdbDatabaseTransactionError> {
        let _ = store_names;
        match self.absent {}
    }

    /// `IDBDatabase.transaction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transaction", throws))]
    pub fn transaction_with_mode(
        &self,
        store_names: StringOrStringSequence,
        mode: IdbTransactionMode,
    ) -> Result<IdbTransaction, IdbDatabaseTransactionError> {
        let _ = (store_names, mode);
        match self.absent {}
    }

    /// `IDBDatabase.transaction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transaction", throws))]
    pub fn transaction_with_mode_and_options(
        &self,
        store_names: StringOrStringSequence,
        mode: IdbTransactionMode,
        options: &IdbTransactionOptions,
    ) -> Result<IdbTransaction, IdbDatabaseTransactionError> {
        let _ = (store_names, mode, options);
        match self.absent {}
    }

    /// `IDBDatabase.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `IDBDatabase.createObjectStore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createObjectStore", throws))]
    pub fn create_object_store(
        &self,
        name: &str,
    ) -> Result<IdbObjectStore, IdbDatabaseCreateObjectStoreError> {
        let _ = name;
        match self.absent {}
    }

    /// `IDBDatabase.createObjectStore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createObjectStore", throws))]
    pub fn create_object_store_with_options(
        &self,
        name: &str,
        options: &IdbObjectStoreParameters,
    ) -> Result<IdbObjectStore, IdbDatabaseCreateObjectStoreError> {
        let _ = (name, options);
        match self.absent {}
    }

    /// `IDBDatabase.deleteObjectStore`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteObjectStore", throws))]
    pub fn delete_object_store(&self, name: &str) -> Result<(), IdbDatabaseDeleteObjectStoreError> {
        let _ = name;
        match self.absent {}
    }
}

impl IdbDatabase {
    /// `IDBDatabase.onabort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onabort"))]
    pub fn onabort(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBDatabase.onabort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onabort"))]
    pub fn set_onabort(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IDBDatabase.onclose`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclose"))]
    pub fn onclose(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBDatabase.onclose`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclose"))]
    pub fn set_onclose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IDBDatabase.onversionchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onversionchange"))]
    pub fn onversionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBDatabase.onversionchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onversionchange"))]
    pub fn set_onversionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
