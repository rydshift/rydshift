// What `observable` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl EventTarget {
    /// `EventTarget.when`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EventTarget.when`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "when"))]
    pub fn when(
        &self,
        feature: crate::web::sys::features::EventTargetWhen,
        type_: &str,
    ) -> Observable {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `EventTarget.when`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EventTarget.when`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "when"))]
    pub fn when_with_options(
        &self,
        feature: crate::web::sys::features::EventTargetWhen,
        type_: &str,
        options: &ObservableEventListenerOptions,
    ) -> Observable {
        let _ = (feature, type_, options);
        match self.absent {}
    }
}

/// `Subscriber`: [MDN](https://developer.mozilla.org/docs/Web/API/Subscriber).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Subscriber"))]
pub struct Subscriber {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Subscriber {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Subscriber {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Subscriber {}

impl Handle for Subscriber {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Subscriber {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Subscriber"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Subscriber {
    /// `Subscriber.next`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.next`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "next"))]
    pub fn next(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `Subscriber.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error(&self, error: &JsValue) {
        let _ = error;
        match self.absent {}
    }

    /// `Subscriber.complete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.complete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "complete"))]
    pub fn complete(&self) {
        match self.absent {}
    }

    /// `Subscriber.addTeardown`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.addTeardown`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addTeardown"))]
    pub fn add_teardown(&self, teardown: &JsFunction) {
        let _ = teardown;
        match self.absent {}
    }

    /// `Subscriber.active`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.active`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "active"))]
    pub fn active(&self) -> bool {
        match self.absent {}
    }

    /// `Subscriber.signal`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber.signal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }
}

/// `Observable`: [MDN](https://developer.mozilla.org/docs/Web/API/Observable).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Observable`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Observable"))]
pub struct Observable {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Observable {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Observable {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Observable {}

impl Handle for Observable {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Observable {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Observable"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
