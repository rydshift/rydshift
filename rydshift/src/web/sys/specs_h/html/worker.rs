// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Worker`: [MDN](https://developer.mozilla.org/docs/Web/API/Worker).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Worker"))]
pub struct Worker {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Worker {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Worker {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Worker {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Worker {}

impl Handle for Worker {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Worker {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Worker"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Worker {
    /// `new Worker(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Worker", throws))]
    pub fn new(scope: &Global, script_url: TrustedScriptUrlOrString) -> Result<Worker, JsError> {
        let _ = script_url;
        match scope.absent {}
    }

    /// `new Worker(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Worker", throws))]
    pub fn new_with_options(
        scope: &Global,
        script_url: TrustedScriptUrlOrString,
        options: &WorkerOptions,
    ) -> Result<Worker, JsError> {
        let _ = (script_url, options);
        match scope.absent {}
    }

    /// `Worker.terminate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "terminate"))]
    pub fn terminate(&self) {
        match self.absent {}
    }

    /// `Worker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_object_sequence(
        &self,
        message: &JsValue,
        transfer: &[JsValue],
    ) -> Result<(), JsError> {
        let _ = (message, transfer);
        match self.absent {}
    }

    /// `Worker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(&self, message: &JsValue) -> Result<(), JsError> {
        let _ = message;
        match self.absent {}
    }

    /// `Worker.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_structured_serialize_options(
        &self,
        message: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<(), JsError> {
        let _ = (message, options);
        match self.absent {}
    }

    /// `Worker.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `Worker.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Worker.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `Worker.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Worker {
    /// `Worker.onmessageerror`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Worker.messageerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(
        &self,
        feature: crate::web::sys::features::WorkerOnmessageerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Worker.onmessageerror`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Worker.messageerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(
        &self,
        feature: crate::web::sys::features::WorkerOnmessageerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
