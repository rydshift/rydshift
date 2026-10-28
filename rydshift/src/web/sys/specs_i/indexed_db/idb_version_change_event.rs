// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBVersionChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBVersionChangeEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBVersionChangeEvent"))]
pub struct IdbVersionChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for IdbVersionChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for IdbVersionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbVersionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbVersionChangeEvent {}

impl Handle for IdbVersionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbVersionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBVersionChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbVersionChangeEvent {
    /// `new IDBVersionChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "IDBVersionChangeEvent", throws)
    )]
    pub fn new(scope: &Global, type_: &str) -> Result<IdbVersionChangeEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new IDBVersionChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "IDBVersionChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &IdbVersionChangeEventInit,
    ) -> Result<IdbVersionChangeEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `IDBVersionChangeEvent.oldVersion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldVersion"))]
    pub fn old_version(&self) -> u64 {
        match self.absent {}
    }

    /// `IDBVersionChangeEvent.newVersion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "newVersion"))]
    pub fn new_version(&self) -> Option<u64> {
        match self.absent {}
    }
}

/// `IDBFactory`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBFactory).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBFactory"))]
pub struct IdbFactory {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbFactory {}

impl Handle for IdbFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbFactory {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBFactory"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbFactory {
    /// `IDBFactory.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open(&self, name: &str) -> Result<IdbOpenDbRequest, IdbFactoryOpenError> {
        let _ = name;
        match self.absent {}
    }

    /// `IDBFactory.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_version(
        &self,
        name: &str,
        version: u64,
    ) -> Result<IdbOpenDbRequest, IdbFactoryOpenError> {
        let _ = (name, version);
        match self.absent {}
    }

    /// `IDBFactory.deleteDatabase`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteDatabase", throws))]
    pub fn delete_database(&self, name: &str) -> Result<IdbOpenDbRequest, SecurityError> {
        let _ = name;
        match self.absent {}
    }

    /// `IDBFactory.databases`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IDBFactory.databases`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "databases", throws, promise))]
    pub fn databases(
        &self,
        feature: crate::web::sys::features::IdbFactoryDatabases,
    ) -> Promised<Result<Vec<IdbDatabaseInfo>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `IDBFactory.cmp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cmp", throws))]
    pub fn cmp(&self, first: &JsValue, second: &JsValue) -> Result<i16, DataError> {
        let _ = (first, second);
        match self.absent {}
    }
}
