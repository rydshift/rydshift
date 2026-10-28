// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBRecord).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBRecord"))]
pub struct IdbRecord {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbRecord {}

impl Handle for IdbRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbRecord {
    /// `IDBRecord.key`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBRecord.key`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key"))]
    pub fn key(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBRecord.primaryKey`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBRecord.primaryKey`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "primaryKey"))]
    pub fn primary_key(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBRecord.value`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBRecord.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> JsValue {
        match self.absent {}
    }
}

/// `IDBCursor`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBCursor).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBCursor"))]
pub struct IdbCursor {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbCursor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbCursor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbCursor {}

impl Handle for IdbCursor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbCursor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBCursor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbCursor {
    /// `IDBCursor.source`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self) -> IdbObjectStoreOrIdbIndex {
        match self.absent {}
    }

    /// `IDBCursor.direction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> IdbCursorDirection {
        match self.absent {}
    }

    /// `IDBCursor.key`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key", throws))]
    pub fn key(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBCursor.primaryKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "primaryKey", throws))]
    pub fn primary_key(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBCursor.request`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "request"))]
    pub fn request(&self) -> IdbRequest {
        match self.absent {}
    }

    /// `IDBCursor.advance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "advance", throws))]
    pub fn advance(&self, count: u32) -> Result<(), IdbCursorAdvanceError> {
        let _ = count;
        match self.absent {}
    }

    /// `IDBCursor.continue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "continue", throws))]
    pub fn continue_(&self) -> Result<(), IdbCursorContinueError> {
        match self.absent {}
    }

    /// `IDBCursor.continue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "continue", throws))]
    pub fn continue_with_key(&self, key: &JsValue) -> Result<(), IdbCursorContinueError> {
        let _ = key;
        match self.absent {}
    }

    /// `IDBCursor.continuePrimaryKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "continuePrimaryKey", throws))]
    pub fn continue_primary_key(
        &self,
        key: &JsValue,
        primary_key: &JsValue,
    ) -> Result<(), IdbCursorContinuePrimaryKeyError> {
        let _ = (key, primary_key);
        match self.absent {}
    }

    /// `IDBCursor.update`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "update", throws))]
    pub fn update(&self, value: &JsValue) -> Result<IdbRequest, IdbCursorUpdateError> {
        let _ = value;
        match self.absent {}
    }
}

impl IdbCursor {
    /// `IDBCursor.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws))]
    pub fn delete(&self) -> Result<IdbRequest, IdbCursorDeleteError> {
        match self.absent {}
    }
}
