// What `web-locks` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.locks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "locks"))]
    pub fn locks(&self) -> LockManager {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.locks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "locks"))]
    pub fn locks(&self) -> LockManager {
        match self.absent {}
    }
}

/// `LockManager`: [MDN](https://developer.mozilla.org/docs/Web/API/LockManager).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LockManager"))]
pub struct LockManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for LockManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LockManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LockManager {}

impl Handle for LockManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LockManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LockManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LockManager {
    /// `LockManager.request`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "request", throws, promise))]
    pub fn request_with_str_and_lock_granted_callback(
        &self,
        name: &str,
        callback: &JsFunction,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (name, callback);
        match self.absent {}
    }

    /// `LockManager.request`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "request", throws, promise))]
    pub fn request_with_str_and_lock_options_and_lock_granted_callback(
        &self,
        name: &str,
        options: &LockOptions,
        callback: &JsFunction,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (name, options, callback);
        match self.absent {}
    }

    /// `LockManager.query`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "query", throws, promise))]
    pub fn query(&self) -> Promised<Result<LockManagerSnapshot, JsError>> {
        match self.absent {}
    }
}

/// `Lock`: [MDN](https://developer.mozilla.org/docs/Web/API/Lock).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Lock"))]
pub struct Lock {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Lock {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Lock {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Lock {}

impl Handle for Lock {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Lock {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Lock"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Lock {
    /// `Lock.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Lock.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mode"))]
    pub fn mode(&self) -> LockMode {
        match self.absent {}
    }
}

/// The dictionary `LockOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LockOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: Option<LockMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ifAvailable"))]
    pub if_available: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "steal"))]
    pub steal: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LockManagerSnapshot`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LockManagerSnapshot {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "held"))]
    pub held: Option<Vec<LockInfo>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pending"))]
    pub pending: Option<Vec<LockInfo>>,
}

/// The enumeration `LockMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LockMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "shared"))]
    Shared,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "exclusive"))]
    Exclusive,
}

/// The dictionary `LockInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LockInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: Option<LockMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clientId"))]
    pub client_id: Option<String>,
}
