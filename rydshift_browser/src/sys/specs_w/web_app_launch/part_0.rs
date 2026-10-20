// What `web-app-launch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.launchQueue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.launchQueue`).
    #[cfg_attr(rydshift, rydshift::host(getter = "launchQueue"))]
    pub fn launch_queue(&self, feature: crate::features::WindowLaunchQueue) -> LaunchQueue {
        let _ = feature;
        match self.absent {}
    }
}

/// `LaunchParams`: [MDN](https://developer.mozilla.org/docs/Web/API/LaunchParams).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchParams`).
#[cfg_attr(rydshift, rydshift::host(interface = "LaunchParams"))]
pub struct LaunchParams {
    pub(in crate::sys) absent: Absent,
}

impl Clone for LaunchParams {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LaunchParams {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LaunchParams {}

impl Handle for LaunchParams {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LaunchParams {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "LaunchParams"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LaunchParams {
    /// `LaunchParams.targetURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchParams.targetURL`).
    #[cfg_attr(rydshift, rydshift::host(getter = "targetURL"))]
    pub fn target_url(&self, feature: crate::features::LaunchParamsTargetUrl) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `LaunchParams.files`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchParams.files`).
    #[cfg_attr(rydshift, rydshift::host(getter = "files"))]
    pub fn files(&self) -> Vec<FileSystemHandle> {
        match self.absent {}
    }
}

/// `LaunchQueue`: [MDN](https://developer.mozilla.org/docs/Web/API/LaunchQueue).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchQueue`).
#[cfg_attr(rydshift, rydshift::host(interface = "LaunchQueue"))]
pub struct LaunchQueue {
    pub(in crate::sys) absent: Absent,
}

impl Clone for LaunchQueue {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LaunchQueue {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LaunchQueue {}

impl Handle for LaunchQueue {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LaunchQueue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "LaunchQueue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LaunchQueue {
    /// `LaunchQueue.setConsumer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchQueue.setConsumer`).
    #[cfg_attr(rydshift, rydshift::host(method = "setConsumer"))]
    pub fn set_consumer(&self, consumer: &JsFunction) {
        let _ = consumer;
        match self.absent {}
    }
}
