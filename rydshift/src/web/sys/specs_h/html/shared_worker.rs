// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SharedWorker`: [MDN](https://developer.mozilla.org/docs/Web/API/SharedWorker).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SharedWorker"))]
pub struct SharedWorker {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SharedWorker {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SharedWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SharedWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SharedWorker {}

impl Handle for SharedWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SharedWorker {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SharedWorker"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SharedWorker {
    /// `new SharedWorker(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker.SharedWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SharedWorker", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::SharedWorker,
        script_url: TrustedScriptUrlOrString,
    ) -> Result<SharedWorker, JsError> {
        let _ = (feature, script_url);
        match scope.absent {}
    }

    /// `new SharedWorker(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker.SharedWorker`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SharedWorker", throws))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::SharedWorker,
        script_url: TrustedScriptUrlOrString,
        options: StringOrSharedWorkerOptions,
    ) -> Result<SharedWorker, JsError> {
        let _ = (feature, script_url, options);
        match scope.absent {}
    }

    /// `SharedWorker.port`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker.port`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self) -> MessagePort {
        match self.absent {}
    }

    /// `SharedWorker.onerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `SharedWorker.onerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `WorkerNavigator`: [MDN](https://developer.mozilla.org/docs/Web/API/WorkerNavigator).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WorkerNavigator"))]
pub struct WorkerNavigator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WorkerNavigator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WorkerNavigator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WorkerNavigator {}

impl Handle for WorkerNavigator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WorkerNavigator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WorkerNavigator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
