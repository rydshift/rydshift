// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CloseWatcher`: [MDN](https://developer.mozilla.org/docs/Web/API/CloseWatcher).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CloseWatcher"))]
pub struct CloseWatcher {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for CloseWatcher {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for CloseWatcher {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CloseWatcher {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CloseWatcher {}

impl Handle for CloseWatcher {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CloseWatcher {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CloseWatcher"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CloseWatcher {
    /// `new CloseWatcher(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.CloseWatcher`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CloseWatcher"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::CloseWatcher) -> CloseWatcher {
        let _ = feature;
        match scope.absent {}
    }

    /// `new CloseWatcher(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.CloseWatcher`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CloseWatcher"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::CloseWatcher,
        options: &CloseWatcherOptions,
    ) -> CloseWatcher {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `CloseWatcher.requestClose`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.requestClose`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestClose"))]
    pub fn request_close(&self) {
        match self.absent {}
    }

    /// `CloseWatcher.close`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `CloseWatcher.destroy`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }

    /// `CloseWatcher.oncancel`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncancel"))]
    pub fn oncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `CloseWatcher.oncancel`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncancel"))]
    pub fn set_oncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `CloseWatcher.onclose`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.close_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclose"))]
    pub fn onclose(&self) -> JsValue {
        match self.absent {}
    }

    /// `CloseWatcher.onclose`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CloseWatcher.close_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclose"))]
    pub fn set_onclose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `DataTransfer`: [MDN](https://developer.mozilla.org/docs/Web/API/DataTransfer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DataTransfer"))]
pub struct DataTransfer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DataTransfer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DataTransfer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DataTransfer {}

impl Handle for DataTransfer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DataTransfer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DataTransfer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
