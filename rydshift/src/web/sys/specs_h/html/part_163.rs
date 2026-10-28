// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DedicatedWorkerGlobalScope {
    /// `DedicatedWorkerGlobalScope.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.postMessage`.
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

    /// `DedicatedWorkerGlobalScope.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(&self, message: &JsValue) -> Result<(), JsError> {
        let _ = message;
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.postMessage`.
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

    /// `DedicatedWorkerGlobalScope.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.requestAnimationFrame`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestAnimationFrame", throws))]
    pub fn request_animation_frame(&self, callback: &JsFunction) -> Result<u32, NotSupportedError> {
        let _ = callback;
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.cancelAnimationFrame`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelAnimationFrame", throws))]
    pub fn cancel_animation_frame(&self, handle: u32) -> Result<(), NotSupportedError> {
        let _ = handle;
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }
}

impl DedicatedWorkerGlobalScope {
    /// `DedicatedWorkerGlobalScope.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SharedWorkerGlobalScope`: [MDN](https://developer.mozilla.org/docs/Web/API/SharedWorkerGlobalScope).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SharedWorkerGlobalScope"))]
pub struct SharedWorkerGlobalScope {
    pub(in crate::web::sys) parent: WorkerGlobalScope,
}

impl std::ops::Deref for SharedWorkerGlobalScope {
    type Target = WorkerGlobalScope;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WorkerGlobalScope {
        &self.parent
    }
}

impl Clone for SharedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SharedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SharedWorkerGlobalScope {}

impl Handle for SharedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SharedWorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SharedWorkerGlobalScope"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SharedWorkerGlobalScope {
    /// `SharedWorkerGlobalScope.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `SharedWorkerGlobalScope.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `SharedWorkerGlobalScope.onconnect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `SharedWorkerGlobalScope.onconnect`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
