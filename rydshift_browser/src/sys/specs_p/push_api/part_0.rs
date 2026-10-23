// What `push-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.pushManager`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.Window.pushManager`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pushManager"))]
    pub fn push_manager(&self, feature: crate::features::WindowPushManager) -> PushManager {
        let _ = feature;
        match self.absent {}
    }
}

/// `PushManager`: [MDN](https://developer.mozilla.org/docs/Web/API/PushManager).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PushManager"))]
pub struct PushManager {
    pub(in crate::sys) absent: Absent,
}

impl Clone for PushManager {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushManager {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushManager {}

impl Handle for PushManager {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushManager {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PushManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PushManager {
    /// `PushManager.supportedContentEncodings`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushManager.supportedContentEncodings_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_getter = "PushManager.supportedContentEncodings")
    )]
    pub fn supported_content_encodings(
        scope: &Global,
        feature: crate::features::PushManagerSupportedContentEncodings,
    ) -> Vec<String> {
        let _ = feature;
        match scope.absent {}
    }

    /// `PushManager.subscribe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "subscribe", throws, promise))]
    pub fn subscribe(&self) -> Promised<Result<PushSubscription, JsError>> {
        match self.absent {}
    }

    /// `PushManager.subscribe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "subscribe", throws, promise))]
    pub fn subscribe_with_options(
        &self,
        options: &PushSubscriptionOptionsInit,
    ) -> Promised<Result<PushSubscription, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `PushManager.getSubscription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSubscription", throws, promise))]
    pub fn get_subscription(&self) -> Promised<Result<Option<PushSubscription>, AbortError>> {
        match self.absent {}
    }

    /// `PushManager.permissionState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "permissionState", promise))]
    pub fn permission_state(&self) -> Promised<PermissionState> {
        match self.absent {}
    }

    /// `PushManager.permissionState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "permissionState", promise))]
    pub fn permission_state_with_options(
        &self,
        options: &PushSubscriptionOptionsInit,
    ) -> Promised<PermissionState> {
        let _ = options;
        match self.absent {}
    }
}

/// `PushSubscriptionOptions`: [MDN](https://developer.mozilla.org/docs/Web/API/PushSubscriptionOptions).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PushSubscriptionOptions"))]
pub struct PushSubscriptionOptions {
    pub(in crate::sys) absent: Absent,
}

impl Clone for PushSubscriptionOptions {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushSubscriptionOptions {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushSubscriptionOptions {}

impl Handle for PushSubscriptionOptions {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushSubscriptionOptions {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PushSubscriptionOptions"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PushSubscriptionOptions {
    /// `PushSubscriptionOptions.userVisibleOnly`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionOptions.userVisibleOnly`).
    #[cfg_attr(rydshift, rydshift::host(getter = "userVisibleOnly"))]
    pub fn user_visible_only(
        &self,
        feature: crate::features::PushSubscriptionOptionsUserVisibleOnly,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `PushSubscriptionOptions.applicationServerKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "applicationServerKey", throws))]
    pub fn application_server_key(&self) -> Result<Option<Vec<u8>>, JsError> {
        match self.absent {}
    }
}

/// `PushSubscription`: [MDN](https://developer.mozilla.org/docs/Web/API/PushSubscription).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PushSubscription"))]
pub struct PushSubscription {
    pub(in crate::sys) absent: Absent,
}

impl Clone for PushSubscription {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushSubscription {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushSubscription {}

impl Handle for PushSubscription {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushSubscription {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PushSubscription"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
