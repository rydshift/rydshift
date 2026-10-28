// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IDBRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBRequest).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBRequest"))]
pub struct IdbRequest {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for IdbRequest {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for IdbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbRequest {}

impl Handle for IdbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBRequest"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbRequest {
    /// `IDBRequest.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result", throws))]
    pub fn result(&self) -> Result<JsValue, InvalidStateError> {
        match self.absent {}
    }

    /// `IDBRequest.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error", throws))]
    pub fn error(&self) -> Result<Option<DomException>, InvalidStateError> {
        match self.absent {}
    }

    /// `IDBRequest.source`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self) -> Option<IdbObjectStoreOrIdbIndexOrIdbCursor> {
        match self.absent {}
    }

    /// `IDBRequest.transaction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transaction"))]
    pub fn transaction(&self) -> Option<IdbTransaction> {
        match self.absent {}
    }

    /// `IDBRequest.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> IdbRequestReadyState {
        match self.absent {}
    }

    /// `IDBRequest.onsuccess`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsuccess"))]
    pub fn onsuccess(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBRequest.onsuccess`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsuccess"))]
    pub fn set_onsuccess(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IDBRequest.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBRequest.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `IDBOpenDBRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBOpenDBRequest).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBOpenDBRequest"))]
pub struct IdbOpenDbRequest {
    pub(in crate::web::sys) parent: IdbRequest,
}

impl std::ops::Deref for IdbOpenDbRequest {
    type Target = IdbRequest;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &IdbRequest {
        &self.parent
    }
}

impl Clone for IdbOpenDbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbOpenDbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbOpenDbRequest {}

impl Handle for IdbOpenDbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbOpenDbRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBOpenDBRequest"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbOpenDbRequest {
    /// `IDBOpenDBRequest.onblocked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onblocked"))]
    pub fn onblocked(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBOpenDBRequest.onblocked`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onblocked"))]
    pub fn set_onblocked(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IDBOpenDBRequest.onupgradeneeded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onupgradeneeded"))]
    pub fn onupgradeneeded(&self) -> JsValue {
        match self.absent {}
    }

    /// `IDBOpenDBRequest.onupgradeneeded`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onupgradeneeded"))]
    pub fn set_onupgradeneeded(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
