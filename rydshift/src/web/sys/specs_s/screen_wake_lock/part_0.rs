// What `screen-wake-lock` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.wakeLock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.wakeLock`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wakeLock"))]
    pub fn wake_lock(&self, feature: crate::web::sys::features::NavigatorWakeLock) -> WakeLock {
        let _ = feature;
        match self.absent {}
    }
}

/// `WakeLock`: [MDN](https://developer.mozilla.org/docs/Web/API/WakeLock).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WakeLock"))]
pub struct WakeLock {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WakeLock {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WakeLock {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WakeLock {}

impl Handle for WakeLock {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WakeLock {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WakeLock"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WakeLock {
    /// `WakeLock.request`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock.request`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "request", throws, promise))]
    pub fn request(&self) -> Promised<Result<WakeLockSentinel, JsError>> {
        match self.absent {}
    }

    /// `WakeLock.request`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock.request`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "request", throws, promise))]
    pub fn request_with_type(
        &self,
        type_: WakeLockType,
    ) -> Promised<Result<WakeLockSentinel, JsError>> {
        let _ = type_;
        match self.absent {}
    }
}

/// `WakeLockSentinel`: [MDN](https://developer.mozilla.org/docs/Web/API/WakeLockSentinel).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WakeLockSentinel"))]
pub struct WakeLockSentinel {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for WakeLockSentinel {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for WakeLockSentinel {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WakeLockSentinel {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WakeLockSentinel {}

impl Handle for WakeLockSentinel {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WakeLockSentinel {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WakeLockSentinel"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WakeLockSentinel {
    /// `WakeLockSentinel.released`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.released`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "released"))]
    pub fn released(&self, feature: crate::web::sys::features::WakeLockSentinelReleased) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `WakeLockSentinel.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> WakeLockType {
        match self.absent {}
    }

    /// `WakeLockSentinel.release`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.release`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "release", promise))]
    pub fn release(&self) -> Promised<()> {
        match self.absent {}
    }

    /// `WakeLockSentinel.onrelease`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.release_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onrelease"))]
    pub fn onrelease(&self) -> JsValue {
        match self.absent {}
    }

    /// `WakeLockSentinel.onrelease`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.release_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onrelease"))]
    pub fn set_onrelease(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `WakeLockType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WakeLockType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "screen"))]
    Screen,
}
