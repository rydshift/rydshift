// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AbortController`: [MDN](https://developer.mozilla.org/docs/Web/API/AbortController).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AbortController"))]
pub struct AbortController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AbortController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbortController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbortController {}

impl Handle for AbortController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbortController {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AbortController"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AbortController {
    /// `new AbortController(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "AbortController"))]
    pub fn new(scope: &Global) -> AbortController {
        match scope.absent {}
    }

    /// `AbortController.signal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }

    /// `AbortController.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort"))]
    pub fn abort(&self) {
        match self.absent {}
    }

    /// `AbortController.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort"))]
    pub fn abort_with_reason(&self, reason: &JsValue) {
        let _ = reason;
        match self.absent {}
    }
}

/// `AbortSignal`: [MDN](https://developer.mozilla.org/docs/Web/API/AbortSignal).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AbortSignal"))]
pub struct AbortSignal {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for AbortSignal {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for AbortSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbortSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbortSignal {}

impl Handle for AbortSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbortSignal {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AbortSignal"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AbortSignal {
    /// `AbortSignal.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "AbortSignal.abort"))]
    pub fn abort(scope: &Global) -> AbortSignal {
        match scope.absent {}
    }

    /// `AbortSignal.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "AbortSignal.abort"))]
    pub fn abort_with_reason(scope: &Global, reason: &JsValue) -> AbortSignal {
        let _ = reason;
        match scope.absent {}
    }

    /// `AbortSignal.timeout`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AbortSignal.timeout_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "AbortSignal.timeout"))]
    pub fn timeout(
        scope: &Global,
        feature: crate::web::sys::features::AbortSignalTimeout,
        milliseconds: u64,
    ) -> AbortSignal {
        let _ = (feature, milliseconds);
        match scope.absent {}
    }

    /// `AbortSignal.any`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "AbortSignal.any"))]
    pub fn any(scope: &Global, signals: &[AbortSignal]) -> AbortSignal {
        let _ = signals;
        match scope.absent {}
    }

    /// `AbortSignal.aborted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "aborted"))]
    pub fn aborted(&self) -> bool {
        match self.absent {}
    }

    /// `AbortSignal.reason`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reason"))]
    pub fn reason(&self) -> JsValue {
        match self.absent {}
    }

    /// `AbortSignal.throwIfAborted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "throwIfAborted"))]
    pub fn throw_if_aborted(&self) {
        match self.absent {}
    }

    /// `AbortSignal.onabort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onabort"))]
    pub fn onabort(&self) -> JsValue {
        match self.absent {}
    }

    /// `AbortSignal.onabort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onabort"))]
    pub fn set_onabort(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
