// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BroadcastChannel {
    /// `new BroadcastChannel(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "BroadcastChannel", throws))]
    pub fn new(scope: &Global, name: &str) -> Result<BroadcastChannel, JsError> {
        let _ = name;
        match scope.absent {}
    }

    /// `BroadcastChannel.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `BroadcastChannel.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "postMessage", throws))]
    pub fn post_message(&self, message: &JsValue) -> Result<(), InvalidStateError> {
        let _ = message;
        match self.absent {}
    }

    /// `BroadcastChannel.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `BroadcastChannel.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `BroadcastChannel.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `BroadcastChannel.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `BroadcastChannel.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `WorkerGlobalScope`: [MDN](https://developer.mozilla.org/docs/Web/API/WorkerGlobalScope).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WorkerGlobalScope"))]
pub struct WorkerGlobalScope {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for WorkerGlobalScope {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for WorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WorkerGlobalScope {}

impl Handle for WorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// The scope as what every global scope has.
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    pub fn as_global(&self) -> &Global {
        match self.absent {}
    }
}

impl Interface for WorkerGlobalScope {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WorkerGlobalScope"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.self`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "self"))]
    pub fn self_(&self) -> WorkerGlobalScope {
        match self.absent {}
    }

    /// `WorkerGlobalScope.location`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "location"))]
    pub fn location(&self) -> WorkerLocation {
        match self.absent {}
    }

    /// `WorkerGlobalScope.navigator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "navigator"))]
    pub fn navigator(&self) -> WorkerNavigator {
        match self.absent {}
    }

    /// `WorkerGlobalScope.importScripts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "importScripts", throws, variadic))]
    pub fn import_scripts(&self, urls: &[TrustedScriptUrlOrString]) -> Result<(), JsError> {
        let _ = urls;
        match self.absent {}
    }

    /// `WorkerGlobalScope.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `WorkerGlobalScope.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WorkerGlobalScope.onlanguagechange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerGlobalScope.languagechange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onlanguagechange"))]
    pub fn onlanguagechange(
        &self,
        feature: crate::features::WorkerGlobalScopeOnlanguagechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `WorkerGlobalScope.onlanguagechange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerGlobalScope.languagechange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onlanguagechange"))]
    pub fn set_onlanguagechange(
        &self,
        feature: crate::features::WorkerGlobalScopeOnlanguagechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WorkerGlobalScope.onoffline`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.offline_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onoffline"))]
    pub fn onoffline(&self, feature: crate::features::WorkerGlobalScopeOnoffline) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `WorkerGlobalScope.onoffline`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.offline_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onoffline"))]
    pub fn set_onoffline(
        &self,
        feature: crate::features::WorkerGlobalScopeOnoffline,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
